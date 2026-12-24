//! The `HEALTHCHECK` command of both images, which hold no shell and no HTTP
//! client. Dependency-free, so it adds nothing to patch to them.

use std::{
    env,
    io::{self, BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    process::ExitCode,
    time::Duration,
};

const TIMEOUT: Duration = Duration::from_secs(2);
const MAX_STATUS_LINE: u64 = 256;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [variable, path] = args.as_slice() else {
        eprintln!(
            "usage: cinelist-healthcheck <variable holding the listen address or port> <path>"
        );
        return ExitCode::FAILURE;
    };
    let Some(port) = env::var(variable).ok().as_deref().and_then(listen_port) else {
        eprintln!("{variable} holds no port");
        return ExitCode::FAILURE;
    };
    match status(port, path) {
        Ok(200..300) => ExitCode::SUCCESS,
        Ok(status) => {
            eprintln!("{path} answered {status}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("{path} is unreachable: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The port of `8080`, `0.0.0.0:8080` or `[::]:8080`.
fn listen_port(listen: &str) -> Option<u16> {
    listen.rsplit(':').next()?.parse().ok()
}

fn status(port: u16, path: &str) -> io::Result<u16> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )?;

    let mut line = String::new();
    BufReader::new(stream.take(MAX_STATUS_LINE)).read_line(&mut line)?;
    line.split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "not an HTTP response"))
}

#[cfg(test)]
mod tests {
    use std::{net::TcpListener, thread};

    use super::*;

    fn server_answering(response: &'static str) -> u16 {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut request = BufReader::new(stream);
            let mut line = String::new();
            while request.read_line(&mut line).unwrap() > 2 {
                line.clear();
            }
            request.get_mut().write_all(response.as_bytes()).unwrap();
        });
        port
    }

    #[test]
    fn reads_the_port_of_every_listen_form() {
        for listen in ["8080", "0.0.0.0:8080", "[::]:8080"] {
            let port = listen_port(listen);

            assert_eq!(port, Some(8080), "{listen}");
        }
    }

    #[test]
    fn finds_no_port_in_a_bare_address() {
        let port = listen_port("0.0.0.0");

        assert_eq!(port, None);
    }

    #[test]
    fn returns_the_status_the_server_answers() {
        let port = server_answering("HTTP/1.1 503 Service Unavailable\r\n\r\n");

        let result = status(port, "/health");

        assert_eq!(result.unwrap(), 503);
    }

    #[test]
    fn rejects_an_answer_that_is_not_http() {
        let port = server_answering("hello\r\n");

        let result = status(port, "/health");

        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn fails_when_nothing_listens() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let result = status(port, "/health");

        assert!(result.is_err());
    }
}
