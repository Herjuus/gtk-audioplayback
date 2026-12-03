use std::process::{Child, Command, ExitStatus};

pub struct LoopbackConfig {
    /// Capture node name (`pw-loopback --capture`).
    pub input: String,
    /// Playback node name (`pw-loopback --playback`); `None` uses the default output.
    pub output: Option<String>,
    /// `PIPEWIRE_LATENCY` value, e.g. `128/48000`; `None` uses PipeWire's default.
    pub latency: Option<String>,
}

/// Owns the running `pw-loopback` process.
#[derive(Default)]
pub struct PlaybackController {
    child: Option<Child>,
}

impl PlaybackController {
    pub fn is_running(&self) -> bool {
        self.child.is_some()
    }

    /// (Re)starts `pw-loopback` with the given configuration.
    pub fn start(&mut self, config: &LoopbackConfig) -> std::io::Result<()> {
        self.stop();

        let mut command = Command::new("pw-loopback");
        command.arg("--capture").arg(&config.input);
        if let Some(output) = &config.output {
            command.arg("--playback").arg(output);
        }
        if let Some(latency) = &config.latency {
            command.env("PIPEWIRE_LATENCY", latency);
        }

        println!("Starting {command:?}");
        self.child = Some(command.spawn()?);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            println!("pw-loopback stopped");
        }
    }

    /// Returns the exit status if `pw-loopback` has exited on its own.
    pub fn poll_exit(&mut self) -> Option<ExitStatus> {
        let status = self.child.as_mut()?.try_wait().ok().flatten()?;
        self.child = None;
        Some(status)
    }
}

impl Drop for PlaybackController {
    fn drop(&mut self) {
        self.stop();
    }
}
