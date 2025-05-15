use pingora::protocols::ALPN as PingoraALPN;
use std::env::var;

#[derive(Clone, Copy, Debug)]
pub enum ALPN {
    H1,
    H2,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub upstreams: Vec<String>,
    pub alpn: ALPN,
    pub host: String,
    pub port: u16,
    pub healthcheck: u64,
}

impl From<ALPN> for PingoraALPN {
    fn from(alpn: ALPN) -> Self {
        match alpn {
            ALPN::H1 => PingoraALPN::H1,
            ALPN::H2 => PingoraALPN::H2,
        }
    }
}

impl Config {
    pub fn from_env() -> Self {
        let host = var("LB_HOST").unwrap_or("0.0.0.0".to_string());
        let port = var("LB_PORT")
            .unwrap_or("8000".to_string())
            .parse()
            .unwrap();
        let alpn = match var("LB_ALPN") {
            Ok(alpn) => match alpn.as_str() {
                "h1" | "http1" | "http1.1" => ALPN::H1,
                "h2" | "http2" => ALPN::H2,
                _ => panic!("Invalid Application-Layer Protocol Negotiation. Expected `h1`, `http1`, `http1.1`, `h2`, `http2` but got {alpn:?}"),
            }
            _ => ALPN::H1,
        };
        let upstreams = match var("LB_UPSTREAMS") {
            Ok(upstreams) => upstreams.split(',').map(|s| s.trim().to_string()).collect(),
            _ => panic!("LB_UPSTREAMS must be set."),
        };
        let healthcheck = var("LB_HEALTH_CHECK")
            .unwrap_or("0".to_string())
            .parse()
            .unwrap();
        Config {
            upstreams,
            alpn,
            host,
            port,
            healthcheck,
        }
    }
}
