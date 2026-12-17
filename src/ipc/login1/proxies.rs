#[zbus::proxy(
	interface	= "org.freedesktop.login1.User",
	default_service	= "org.freedesktop.login1",
	default_path	= "/org/freedesktop/login1/user/self",
	
)]
pub trait User {
	/**
		Get a (s, o) encoded tuple that encodes the X11 display name and session object path
	*/
	#[zbus(
		name	= "Display",
		property(
			emits_changed_signal	= "true"
		),
		
	)]
	fn property_display(&self) -> Result<(String, zbus::OwnedObjectPath), zbus::Error>;
}

#[zbus::proxy(
	interface	= "org.freedesktop.login1.Session",
	default_service	= "org.freedesktop.login1",
)]
pub trait Session {
	/**
		Lock the session
	*/
	#[zbus(
		name	= "Lock",
	)]
	async fn lock(&self) -> Result<(), zbus::Error>;
	
	/**
		Signal triggers when the session unlocks
	*/
	#[zbus(
		name	= "Unlock",
		signal,
	)]
	async fn unlock_signal(&self) -> Result<(), zbus::Error>;
}


