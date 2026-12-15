/**
	Get the owned variant of login1 user session
	
	The object path may subject to change.
*/
pub async fn get(
	bus:	&zbus::Connection,
) -> Result<zbus::OwnedObjectPath, zbus::Error> {
	let proxy = crate::ipc::login1::proxies::UserProxy::new(&bus)
		.await
		?;
		
	let (_display, path) = proxy
		.property_display()
		.await
		?;
	
	Ok(path)
}
