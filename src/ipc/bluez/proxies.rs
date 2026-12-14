#[zbus::proxy(
	interface	= "org.bluez.Device1",
	default_service	= "org.bluez",
)]
pub trait Device1 {
	#[zbus(
		property(
			emits_changed_signal	= "const"
		),
		name	= "Alias",
		
	)]
	fn device_alias(&self) -> Result<String, zbus::Error>;
}
