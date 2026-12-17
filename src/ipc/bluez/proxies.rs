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
	
	#[zbus(
		name	= "Disconnected",
		signal
	)]
	/**
		Launches when the device has been disconnected
		
		Returns the reason and a message.
		
		Possible reasons: https://hadess.github.io/bluez/org.bluez.Device.html
	*/
	async fn device_disconnected(&self) -> Result<(String, String), zbus::Error>;
	
	#[zbus(
		name	= "Connect",
	)]
	/**
		Connect to the device
	*/
	async fn connect_device(&self) -> Result<(), zbus::Error>;
}
