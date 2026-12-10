#[derive(thiserror::Error, Debug)]
pub enum MainError {
	#[error("Could not connect to system bus: {0}")]
	SystemBusConnect(zbus::Error),
}
