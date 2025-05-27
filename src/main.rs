mod playback_controller;

use gtk::{
    Application, ApplicationWindow, DropDown, Orientation, Scale, StringList, Switch,
    gio::prelude::{ApplicationExt, ApplicationExtManual},
    glib::{self},
    prelude::{BoxExt, GtkWindowExt, WidgetExt},
};
use playback_controller::PlaybackController;
use serde_json::Value;
use std::{cell::RefCell, process::Command, rc::Rc};

#[derive(Clone)]
pub struct InputDevice {
    id: String,
    description: String,
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("me.herjuus.gtk-audioplayback")
        .build();

    let sources = get_input_sources();
    let controller = PlaybackController::new(sources[0].clone());

    let controller = Rc::new(RefCell::new(controller));
    let sources = Rc::new(sources);

    let controller_clone = controller.clone();
    let sources_clone = sources.clone();

    app.connect_activate(move |app| {
        build_ui(app, sources_clone.clone(), controller_clone.clone());
    });
    app.run()
}

fn build_ui(
    app: &Application,
    sources: Rc<Vec<InputDevice>>,
    controller: Rc<RefCell<PlaybackController>>,
) {
    let descriptions: Vec<_> = sources.iter().map(|d| d.description.as_str()).collect();
    let string_list = StringList::new(&descriptions);

    // INPUT DEFINITIONS

    let container = gtk::Box::new(Orientation::Vertical, 20);
    container.set_valign(gtk::Align::Center);
    container.set_halign(gtk::Align::Center);
    container.set_margin_end(30);
    container.set_margin_top(30);
    container.set_margin_start(30);
    container.set_margin_bottom(30);

    let input_selector = DropDown::new(Some(string_list), None::<gtk::Expression>);
    input_selector.set_width_request(300);
    container.append(&input_selector);

    let toggle = Switch::new();
    toggle.set_valign(gtk::Align::Center);

    let controls_row = gtk::Box::new(Orientation::Horizontal, 10);
    controls_row.set_halign(gtk::Align::Center);

    // controls_row.append(&volume);
    controls_row.append(&toggle);

    container.append(&controls_row);

    // INPUT HANDLING

    toggle.connect_active_notify({
        let controller = controller.clone();
        move |switch| {
            if switch.is_active() {
                controller.borrow_mut().enable();
            } else {
                controller.borrow_mut().disable();
            }
        }
    });

    let sources_clone = sources.clone();
    input_selector.connect_selected_notify(move |i| {
        let index = i.selected();

        if let Some(device) = sources_clone.get(index as usize) {
            controller.borrow_mut().change_device(device.to_owned());
            println!("Selected: {} ({})", device.description, device.id);
        }
    });

    // WINDOW CREATION

    let window = ApplicationWindow::builder()
        .application(app)
        .title("AudioPlayback")
        .default_width(600)
        .child(&container)
        .build();

    window.present();
}

fn get_input_sources() -> Vec<InputDevice> {
    let output = Command::new("pw-dump")
        .output()
        .expect("Failed to list PipeWire nodes");

    let json = String::from_utf8_lossy(&output.stdout);
    let parsed: Vec<Value> = serde_json::from_str(&json).expect("Invalid pw-dump JSON");

    parsed
        .iter()
        .filter_map(|entry| {
            let props = entry.get("info")?.get("props")?;
            let media_class = props.get("media.class")?.as_str()?;
            if media_class != "Audio/Source" {
                return None;
            }
            let node_name = props.get("node.name")?.as_str()?;
            let description = props.get("node.description")?.as_str()?;
            Some(InputDevice {
                id: node_name.to_string(),
                description: description.to_string(),
            })
        })
        .collect()
}
