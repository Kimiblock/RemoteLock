impl super::LoggingConfig {
	#[cfg(debug_assertions)]
	fn debug(&self, msg: impl std::fmt::Display) {
		match self {
			Self::Colour { pups_day }	=> {
				if *pups_day {
					println!(
						"\x1b[38;2;213;161;115m[Debug]\x1b[0m: {}",
						msg
					)
				} else {
					println!(
						"\x1b[38;2;125;241;118m[Debug]\x1b[0m: {}",
						msg
					)
				}
			}
			Self::Plain			=> {
				println!(
					"[Debug]: {}",
					msg
				)
			}
		}
	}
}
