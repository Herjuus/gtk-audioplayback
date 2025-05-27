use std::process::{Child, Command, Stdio};

use crate::InputDevice;

pub struct PlaybackController {
    current_device: InputDevice,
    enabled: bool,
    child: Option<Child>,
}

impl PlaybackController {
    pub fn new(device: InputDevice) -> Self {
        Self {
            current_device: device,
            enabled: false,
            child: None,
        }
    }

    pub fn enable(&mut self) {
        if self.enabled {
            println!("Already enabled");
            return;
        }

        let device = &self.current_device.id;

        match Command::new("pw-loopback")
            .arg("--capture")
            .arg(device)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => {
                self.child = Some(child);
                self.enabled = true;
                println!("pw-loopback started");
            }
            Err(e) => {
                println!("Failed to start pw-loopback: {e}");
            }
        }
    }

    pub fn disable(&mut self) {
        if !self.enabled {
            println!("Already disabled.");
            return;
        }

        if let Some(mut child) = self.child.take() {
            match child.kill() {
                Ok(_) => println!("pw-loopback killed"),
                Err(e) => println!("Failed to kill pw-loopback: {e}"),
            }
        }

        self.enabled = false;
    }

    pub fn change_device(&mut self, new_device: InputDevice) {
        let enabled = self.enabled;

        if enabled {
            self.disable();
        }

        self.current_device = new_device;

        if enabled {
            self.enable();
        }
    }
}

// Kill pw-loopback on shutdown
impl Drop for PlaybackController {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            println!("Cleaned up pw-loopback on drop.");
        }
    }
}
