#[derive(thiserror::Error, Debug)]
pub enum MainError {
	#[error("Could not connect to system bus: {0}")]
	SystemBusConnect(zbus::Error),
	
	#[error("Could not resolve XDG base directories: {0}")]
	Xdg(crate::pref::xdg::XdgError),
	
	#[error("Could not resolve configuration: {0}")]
	Config(crate::pref::config::ConfigError),
	
	#[error("Could not lock session: {0}")]
	Lock(crate::lock::LockError),
}
