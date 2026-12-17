# Remote Lock

This application connects to BlueZ and systemd logind, it locks the current session when the specified Bluetooth device disconnects.

# Configuration

TOML file under `XDG_CONFIG_HOME/top.kimiblock.RemoteLock/config.toml`

```toml
# Device one, full example
#[[devices]]
# Defaults to hci0
#adaptor = "hci0"
# Device address to look for
#address = "11_22_33_44_55_66"
#[devices.event]
# Trigger lock on disconnect, defaults to true
#on_disconnect = true

# Device 2, specifying address separated in : and omitting unnecessary entries
[[devices]]
address = "11:22:33:44:55:66"
```