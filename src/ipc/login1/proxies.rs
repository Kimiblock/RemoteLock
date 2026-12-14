#[zbus::proxy(
	interface	= "org.freedesktop.login1.User",
	default_service	= "org.freedesktop.login1",
	default_path	= "/org/freedesktop/login1/user/self",
	
)]
pub trait User {
	/**
		Get a (s, o) encoded tuple that encodes the X11 display name and session object path
	*/
	#[zbus::proxy(
		name	= "Display",
		property(
			emits_changed_signal	= "true"
		),
		
	)]
	pub async fn property_display(&self) -> Result<(&str, zbus::zvariant::ObjectPath), zbus::Error>;
}

#[zbus::proxy(
	interface	= "org.freedesktop.login1.Session",
	default_service	= "org.freedesktop.login1",
)]
pub trait Session {
	/**
		Lock the session
	*/
	#[zbus::proxy(
		name	= "Lock",
	)]
	pub async fn lock(&self) -> Result<(), zbus::Error>;
}


