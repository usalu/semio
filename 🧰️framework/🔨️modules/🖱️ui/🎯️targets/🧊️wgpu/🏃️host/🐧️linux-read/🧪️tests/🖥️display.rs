use super::*;
use std::os::unix::net::UnixStream;

#[test]
fn unnamed_socket_cannot_become_display_authority() {
    let fixture = include_str!("🖥️display.json");
    assert!(fixture.contains("\"unnamedAccepted\": false"));
    let (client, _server) = UnixStream::pair().unwrap();
    assert!(server_address(&client).is_none());
}

#[cfg(target_os = "linux")]
#[test]
fn abstract_socket_address_preserves_actual_server_identity() {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{SocketAddr, UnixListener};
    let fixture = include_str!("🖥️display.json");
    let prefix = fixture.split_once("\"abstractPrefix\": \"").unwrap().1.split_once("\"").unwrap().0;
    let name = format!("{prefix}{}", std::process::id());
    let address = SocketAddr::from_abstract_name(name.as_bytes()).unwrap();
    let listener = UnixListener::bind_addr(&address).unwrap();
    let client = UnixStream::connect_addr(&address).unwrap();
    let (_server, _) = listener.accept().unwrap();
    let captured = server_address(&client).unwrap();
    assert_eq!(captured.as_abstract_name(), Some(name.as_bytes()));
    let mut owner = super::super::focus::X11FocusOwner::new(73).unwrap();
    owner.set_focused(true);
    let display = X11FocusedDisplay { reader: owner.reader(), address: captured };
    let lease = display.lease().unwrap();
    assert_eq!(display.server_for(lease).unwrap().as_abstract_name(), Some(name.as_bytes()));
    owner.revoke();
    assert!(display.server_for(lease).is_none());
}
