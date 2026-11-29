mod devices;
mod playback_controller;
mod settings;

use devices::Device;
use gtk::{
    Application, ApplicationWindow, Button, DropDown, Entry, Grid, Label, StringList, Switch, glib,
    prelude::*,
};
use playback_controller::{LoopbackConfig, PlaybackController};
use settings::{SavedDevice, Settings, parse_latency};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

/// Also the icon name (data/icons) and the installed .desktop file name.
const APP_ID: &str = "me.herjuus.gtk-audioplayback";
const DEFAULT_OUTPUT_LABEL: &str = "System default";

struct State {
    inputs: Vec<Device>,
    outputs: Vec<Device>,
    settings: Settings,
    controller: PlaybackController,
}

struct Widgets {
    input: DropDown,
    output: DropDown,
    latency: Entry,
    toggle: Switch,
    status: Label,
}

struct AppCtx {
    state: RefCell<State>,
    widgets: Widgets,
    /// Set while the UI is updated programmatically, so signal handlers ignore it.
    syncing: Cell<bool>,
}

impl AppCtx {
    fn sync<R>(&self, f: impl FnOnce() -> R) -> R {
        let previous = self.syncing.replace(true);
        let result = f();
        self.syncing.set(previous);
        result
    }

    fn set_status(&self, text: &str) {
        self.widgets.status.set_text(text);
    }
}

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }

    let grid = Grid::builder()
        .row_spacing(12)
        .column_spacing(12)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(24)
        .margin_end(24)
        .build();

    let input = DropDown::new(None::<StringList>, None::<gtk::Expression>);
    let output = DropDown::new(None::<StringList>, None::<gtk::Expression>);
    for dropdown in [&input, &output] {
        dropdown.set_hexpand(true);
        dropdown.set_width_request(320);
    }

    let latency = Entry::builder()
        .placeholder_text("Default (e.g. 128/48000)")
        .tooltip_text("PIPEWIRE_LATENCY as <quantum>/<rate>. Press Enter to apply while running.")
        .build();

    let refresh = Button::with_label("Refresh devices");
    // Without halign the switch stretches across the (expanding) grid column.
    let toggle = Switch::builder()
        .halign(gtk::Align::Start)
        .valign(gtk::Align::Center)
        .build();
    let status = Label::builder()
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        // Without a cap, the natural width is the whole message on one line and the
        // window's height-for-width measurement goes inconsistent when it changes.
        .max_width_chars(40)
        .css_classes(["dim-label"])
        .build();

    let label = |text: &str| Label::builder().label(text).xalign(1.0).build();
    grid.attach(&label("Input"), 0, 0, 1, 1);
    grid.attach(&input, 1, 0, 2, 1);
    grid.attach(&label("Output"), 0, 1, 1, 1);
    grid.attach(&output, 1, 1, 2, 1);
    grid.attach(&label("Latency"), 0, 2, 1, 1);
    grid.attach(&latency, 1, 2, 2, 1);
    grid.attach(&label("Loopback"), 0, 3, 1, 1);
    grid.attach(&toggle, 1, 3, 1, 1);
    refresh.set_halign(gtk::Align::End);
    grid.attach(&refresh, 2, 3, 1, 1);
    grid.attach(&status, 0, 4, 3, 1);

    let settings = Settings::load();
    latency.set_text(&settings.latency);

    let ctx = Rc::new(AppCtx {
        state: RefCell::new(State {
            inputs: Vec::new(),
            outputs: Vec::new(),
            settings,
            controller: PlaybackController::default(),
        }),
        widgets: Widgets {
            input,
            output,
            latency,
            toggle,
            status,
        },
        syncing: Cell::new(false),
    });

    refresh_devices(&ctx);
    connect_signals(&ctx, &refresh);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("AudioPlayback")
        .icon_name(APP_ID)
        .child(&grid)
        .build();

    // Signal closures keep `ctx` alive, so `Drop` won't run reliably: stop explicitly.
    window.connect_close_request({
        let ctx = ctx.clone();
        move |_| {
            ctx.state.borrow_mut().controller.stop();
            glib::Propagation::Proceed
        }
    });

    window.present();
}

fn connect_signals(ctx: &Rc<AppCtx>, refresh: &Button) {
    let w = &ctx.widgets;

    w.input.connect_selected_notify({
        let ctx = ctx.clone();
        move |_| selection_changed(&ctx)
    });
    w.output.connect_selected_notify({
        let ctx = ctx.clone();
        move |_| selection_changed(&ctx)
    });

    w.latency.connect_changed({
        let ctx = ctx.clone();
        move |entry| {
            let text = entry.text();
            match parse_latency(&text) {
                Ok(_) => entry.remove_css_class("error"),
                Err(_) => entry.add_css_class("error"),
            }
            let mut state = ctx.state.borrow_mut();
            state.settings.latency = text.trim().to_string();
            state.settings.save();
        }
    });
    w.latency.connect_activate({
        let ctx = ctx.clone();
        move |_| restart_if_running(&ctx)
    });

    w.toggle.connect_active_notify({
        let ctx = ctx.clone();
        move |toggle| {
            if ctx.syncing.get() {
                return;
            }
            if toggle.is_active() {
                start(&ctx);
            } else {
                ctx.state.borrow_mut().controller.stop();
                ctx.set_status("Stopped");
            }
        }
    });

    refresh.connect_clicked({
        let ctx = ctx.clone();
        move |_| refresh_devices(&ctx)
    });

    // Notice when pw-loopback dies on its own (bad device name, PipeWire restart, ...).
    glib::timeout_add_local(Duration::from_millis(500), {
        let ctx = Rc::downgrade(ctx);
        move || {
            let Some(ctx) = ctx.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let exited = ctx.state.borrow_mut().controller.poll_exit();
            if let Some(status) = exited {
                ctx.sync(|| ctx.widgets.toggle.set_active(false));
                ctx.set_status(&format!("pw-loopback exited unexpectedly ({status})"));
            }
            glib::ControlFlow::Continue
        }
    });
}

/// Re-reads devices from PipeWire and rebuilds both dropdowns, keeping the saved selection.
/// A saved device that is not connected stays selectable, marked "(not connected)".
fn refresh_devices(ctx: &AppCtx) {
    let scanned = match devices::scan() {
        Ok(devices) => devices,
        Err(e) => {
            ctx.set_status(&e);
            devices::Devices::default()
        }
    };

    let (input_labels, input_index, output_labels, output_index) = {
        let mut state = ctx.state.borrow_mut();
        let state = &mut *state;
        state.inputs = with_saved(scanned.inputs, state.settings.input.as_ref());
        state.outputs = with_saved(scanned.outputs, state.settings.output.as_ref());

        let input_index = index_of(&state.inputs, state.settings.input.as_ref()).unwrap_or(0);
        let output_index =
            index_of(&state.outputs, state.settings.output.as_ref()).map_or(0, |i| i + 1); // 0 is "System default"

        let mut output_labels = vec![DEFAULT_OUTPUT_LABEL.to_string()];
        output_labels.extend(state.outputs.iter().map(label_for));
        (
            state.inputs.iter().map(label_for).collect::<Vec<_>>(),
            input_index,
            output_labels,
            output_index,
        )
    };

    ctx.sync(|| {
        let w = &ctx.widgets;
        fn model(labels: &[String]) -> StringList {
            StringList::new(&labels.iter().map(String::as_str).collect::<Vec<_>>())
        }
        w.input.set_model(Some(&model(&input_labels)));
        w.input.set_selected(input_index as u32);
        w.output.set_model(Some(&model(&output_labels)));
        w.output.set_selected(output_index as u32);
        w.toggle.set_sensitive(!input_labels.is_empty());
    });

    if input_labels.is_empty() && ctx.widgets.status.text().is_empty() {
        ctx.set_status("No audio inputs found");
    }

    // Store whatever ended up selected (e.g. first input on first launch).
    selection_changed(ctx);
}

fn with_saved(mut devices: Vec<Device>, saved: Option<&SavedDevice>) -> Vec<Device> {
    if let Some(saved) = saved
        && !devices.iter().any(|d| d.id == saved.id)
    {
        devices.insert(
            0,
            Device {
                id: saved.id.clone(),
                description: saved.description.clone(),
                available: false,
            },
        );
    }
    devices
}

fn index_of(devices: &[Device], saved: Option<&SavedDevice>) -> Option<usize> {
    let saved = saved?;
    devices.iter().position(|d| d.id == saved.id)
}

fn label_for(device: &Device) -> String {
    if device.available {
        device.description.clone()
    } else {
        format!("{} (not connected)", device.description)
    }
}

fn saved(device: &Device) -> SavedDevice {
    SavedDevice {
        id: device.id.clone(),
        description: device.description.clone(),
    }
}

fn selection_changed(ctx: &AppCtx) {
    if ctx.syncing.get() {
        return;
    }
    let input_index = ctx.widgets.input.selected() as usize;
    let output_index = ctx.widgets.output.selected() as usize;
    {
        let mut state = ctx.state.borrow_mut();
        let state = &mut *state;
        if let Some(device) = state.inputs.get(input_index) {
            state.settings.input = Some(saved(device));
        }
        state.settings.output = output_index
            .checked_sub(1)
            .and_then(|i| state.outputs.get(i))
            .map(saved);
        state.settings.save();
    }
    restart_if_running(ctx);
}

fn restart_if_running(ctx: &AppCtx) {
    if ctx.state.borrow().controller.is_running() {
        start(ctx);
    }
}

/// Starts (or restarts) pw-loopback from the current selection and updates the UI.
fn start(ctx: &AppCtx) {
    let result = (|| {
        let mut state = ctx.state.borrow_mut();
        let state = &mut *state;
        let input = state
            .inputs
            .get(ctx.widgets.input.selected() as usize)
            .ok_or("No input selected")?;
        if !input.available {
            return Err(format!(
                "{} is not connected. Plug it in and press Refresh devices.",
                input.description
            ));
        }
        let output = (ctx.widgets.output.selected() as usize)
            .checked_sub(1)
            .and_then(|i| state.outputs.get(i));
        if let Some(output) = output.filter(|o| !o.available) {
            return Err(format!(
                "{} is not connected. Plug it in and press Refresh devices.",
                output.description
            ));
        }
        let latency = parse_latency(&state.settings.latency)?;

        let config = LoopbackConfig {
            input: input.id.clone(),
            output: output.map(|o| o.id.clone()),
            latency: latency.clone(),
        };
        let summary = format!(
            "Running: {} → {} (latency: {})",
            input.description,
            output.map_or(DEFAULT_OUTPUT_LABEL, |o| o.description.as_str()),
            latency.as_deref().unwrap_or("default"),
        );
        state
            .controller
            .start(&config)
            .map_err(|e| format!("Failed to start pw-loopback: {e}"))?;
        Ok::<_, String>(summary)
    })();

    match result {
        Ok(summary) => {
            ctx.sync(|| ctx.widgets.toggle.set_active(true));
            ctx.set_status(&summary);
        }
        Err(e) => {
            ctx.state.borrow_mut().controller.stop();
            ctx.sync(|| ctx.widgets.toggle.set_active(false));
            ctx.set_status(&e);
        }
    }
}
