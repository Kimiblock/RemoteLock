impl super::LoggingConfig {
	#[cfg(debug_assertions)]
	pub fn debug(&self, msg: impl std::fmt::Display) {
		match self {
			Self::Colour { pups_day }	=> {
				if *pups_day {
					println!(
						"\x1b[38;2;213;161;115m[Debug]\x1b[0m: {}",
						msg
					)
				} else {
					println!(
						"\x1b[38;2;213;161;115m[Debug]\x1b[0m: {}",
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
	pub fn info(&self, msg: impl std::fmt::Display) {
		match self {
			Self::Colour { pups_day }	=> {
				if *pups_day {
					println!(
						"\x1b[38;2;119;222;250m[Info]\x1b[0m: {}",
						msg
					)
				} else {
					println!(
						"\x1b[38;2;213;161;115m[Info]\x1b[0m: {}",
						msg
					)
				}
			}
			Self::Plain			=> {
				println!(
					"[Info]: {}",
					msg
				)
			}
		}
	}
}
