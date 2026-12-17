pub fn default_adaptor() -> String {
	"hci0".into()
}

pub fn default_true() -> bool {
	true
}

impl Default for super::OnEvent {
	fn default() -> Self {
		Self { on_disconnect: true }
	}
}
