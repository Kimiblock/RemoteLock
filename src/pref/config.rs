mod defaults;

mod get;

pub use get::ConfigError;

/**
	The public struct Config implements get() to obtain a configuration from
	XDG_CONFIG_HOME/top.kimiblock.RemoteLock/config.toml
*/
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Config {
	pub devices:	Vec<Device>,
}

/**
	Device represents a device of which RemoteLock monitors.
*/
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Device {
	/**
		Name of the adaptor of which is connected to the device.
		
		Typically and defaults to hci0.
	*/
	#[serde(default = "defaults::default_adaptor")]
	pub adaptor:	String,
	
	/**
		Address of the device, in form of 11:22:33:44:55:66.
		
		Will need transformation before it can be used in API.
	*/
	pub address:	String,
	
	/**
		Configure events to trigger the action
	*/
	#[serde(default)]
	pub event:	OnEvent,
}

/**
	Configure when to take action.
	
	Disconnected is enabled by default
*/
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OnEvent {
	#[serde(default = "defaults::default_true")]
	pub on_disconnect:	bool
}
