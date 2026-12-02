use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, ensure};

const TIMEOUT: Duration = Duration::from_secs(2);
const OK_STATUS: &[u8; 12] = b"HTTP/1.1 200";

/// Probes `/healthz` of the server listening on `bind`.
pub fn run(bind: &str) -> Result<()> {
    let addr = loopback(bind.parse().context("invalid PORTFOLIO_BIND")?);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(probe(addr)));
    receiver
        .recv_timeout(TIMEOUT)
        .with_context(|| format!("no answer from {addr}"))?
}

fn probe(addr: SocketAddr) -> Result<()> {
    let mut stream = TcpStream::connect(addr).with_context(|| format!("connecting to {addr}"))?;

    write!(
        stream,
        "GET /healthz HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .context("sending request")?;
    let mut status = [0; OK_STATUS.len()];
    stream.read_exact(&mut status).context("reading status")?;

    ensure!(
        &status == OK_STATUS,
        "unhealthy: {}",
        String::from_utf8_lossy(&status)
    );
    Ok(())
}

fn loopback(mut addr: SocketAddr) -> SocketAddr {
    if addr.ip().is_unspecified() {
        addr.set_ip(match addr.ip() {
            IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    addr
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    fn serve(response: &'static str) -> (Result<()>, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                if stream.read_exact(&mut byte).is_err() {
                    break;
                }
                request.push(byte[0]);
            }
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8(request).unwrap()
        });
        let result = run(&format!("0.0.0.0:{port}"));
        TcpStream::connect(("127.0.0.1", port)).ok();
        (result, server.join().unwrap())
    }

    #[test]
    fn healthy_server_passes() {
        let (result, request) = serve("HTTP/1.1 200 OK\r\n\r\nok");
        result.unwrap();
        assert!(request.starts_with("GET /healthz HTTP/1.1\r\n"));
    }

    #[test]
    fn error_status_fails() {
        let (result, _) = serve("HTTP/1.1 503 Service Unavailable\r\n\r\n");
        assert!(result.unwrap_err().to_string().contains("503"));
    }

    #[test]
    fn closed_connection_fails() {
        let (result, _) = serve("");
        assert_eq!(result.unwrap_err().to_string(), "reading status");
    }

    #[test]
    fn refused_connection_fails() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let err = run(&addr.to_string()).unwrap_err();
        assert_eq!(err.to_string(), format!("connecting to {addr}"));
    }

    #[test]
    fn silent_server_times_out() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let bind = addr.to_string();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || sender.send(run(&bind)));
        let result = receiver.recv_timeout(TIMEOUT * 3).expect("probe hangs");
        assert_eq!(
            result.unwrap_err().to_string(),
            format!("no answer from {addr}")
        );
    }

    #[test]
    fn unparsable_bind_fails() {
        let err = run("localhost").unwrap_err();
        assert_eq!(err.to_string(), "invalid PORTFOLIO_BIND");
    }

    #[test]
    fn only_unspecified_addresses_map_to_loopback() {
        for (bind, expected) in [
            ("0.0.0.0:3000", "127.0.0.1:3000"),
            ("[::]:3000", "[::1]:3000"),
            ("10.0.0.5:80", "10.0.0.5:80"),
        ] {
            assert_eq!(
                loopback(bind.parse().unwrap()),
                expected.parse::<SocketAddr>().unwrap()
            );
        }
    }
}
