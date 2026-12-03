use serde_json::Value;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct Device {
    /// PipeWire `node.name`, passed to `pw-loopback -C/-P`.
    pub id: String,
    pub description: String,
    /// `false` for a remembered device that is not currently present.
    pub available: bool,
}

#[derive(Default)]
pub struct Devices {
    pub inputs: Vec<Device>,
    pub outputs: Vec<Device>,
}

/// Lists PipeWire audio sources (inputs) and sinks (outputs) using `pw-dump`.
pub fn scan() -> Result<Devices, String> {
    let output = Command::new("pw-dump")
        .output()
        .map_err(|e| format!("Failed to run pw-dump: {e}"))?;
    if !output.status.success() {
        return Err(format!("pw-dump failed: {}", output.status));
    }

    let parsed: Vec<Value> =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("Invalid pw-dump JSON: {e}"))?;

    let mut devices = Devices::default();
    for entry in &parsed {
        let Some(props) = entry.get("info").and_then(|info| info.get("props")) else {
            continue;
        };
        let get = |key: &str| props.get(key).and_then(Value::as_str);
        let (Some(class), Some(name)) = (get("media.class"), get("node.name")) else {
            continue;
        };
        let device = Device {
            id: name.to_string(),
            description: get("node.description")
                .or_else(|| get("node.nick"))
                .unwrap_or(name)
                .to_string(),
            available: true,
        };
        match class {
            "Audio/Source" => devices.inputs.push(device),
            "Audio/Sink" => devices.outputs.push(device),
            _ => {}
        }
    }

    devices
        .inputs
        .sort_by(|a, b| a.description.cmp(&b.description));
    devices
        .outputs
        .sort_by(|a, b| a.description.cmp(&b.description));
    Ok(devices)
}
