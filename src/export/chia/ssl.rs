use std::error::Error;
use std::fs;
use std::net::TcpStream;
use std::time::Duration;

use native_tls::{Certificate, Identity, TlsConnector, TlsStream};

fn load_ssl_certs() -> Result<(Vec<u8>, Vec<u8>), String> {
    let dir = dirs::home_dir()
        .ok_or("Couldn't get path to the user's home directory.")?
        .join(".chia/mainnet/config/ssl/daemon");
    let read = |name: &str| {
        let path = dir.join(name);
        fs::read(&path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))
    };

    Ok((read("private_daemon.crt")?, read("private_daemon.key")?))
}

pub fn connect(host: &str, port: u16) -> Result<TlsStream<TcpStream>, Box<dyn Error>> {
    let (crt, key) = load_ssl_certs()?;
    let identity = Identity::from_pkcs8(&crt, &key)?;
    let expected = Certificate::from_pem(&crt)?;
    // Chia's private certificate isn't issued for localhost. Pin the daemon's
    // certificate below before allowing any WebSocket traffic.
    let connector = TlsConnector::builder()
        .identity(identity)
        .danger_accept_invalid_certs(true)
        .build()?;

    let tcp = TcpStream::connect((host, port))
        .map_err(|e| format!("Couldn't connect to the Chia daemon: {e}"))?;
    tcp.set_read_timeout(Some(Duration::from_secs(10)))?;
    tcp.set_write_timeout(Some(Duration::from_secs(10)))?;

    let stream = connector.connect(host, tcp)?;
    let peer = stream
        .peer_certificate()?
        .ok_or("Missing Chia daemon certificate.")?;
    if peer.to_der()? != expected.to_der()? {
        return Err("Chia daemon certificate does not match private_daemon.crt.".into());
    }
    Ok(stream)
}
