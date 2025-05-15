mod config;

use config::{Config, ALPN};
use pingora::{
    apps::HttpServerOptions,
    lb::{health_check, selection::RoundRobin, LoadBalancer},
    proxy::{http_proxy_service, ProxyHttp, Session},
    server::{configuration::Opt, Server},
    services::background::background_service,
    upstreams::peer::HttpPeer,
    Error, ErrorType, Result,
};
use std::{sync::Arc, time::Duration};

pub struct LB {
    alpn: ALPN,
    lb: Arc<LoadBalancer<RoundRobin>>,
}

#[async_trait::async_trait]
impl ProxyHttp for LB {
    type CTX = ALPN;
    fn new_ctx(&self) -> Self::CTX {
        self.alpn
    }

    async fn upstream_peer(&self, _session: &mut Session, ctx: &mut ALPN) -> Result<Box<HttpPeer>> {
        let upstream = self
            .lb
            .select(b"", 128)
            .ok_or(Error::new(ErrorType::ConnectNoRoute))?;
        log::trace!("upstream peer is: {upstream:?}");
        let mut peer = Box::new(HttpPeer::new(upstream, false, String::new()));
        peer.options.alpn = (*ctx).into();
        Ok(peer)
    }
}

pub fn start() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env();
    log::info!("Upstreams {config:?}");
    let opt = Opt::parse_args();
    log::info!("Booting server with {opt:?}");
    let mut server = Server::new(Some(opt))?;
    server.bootstrap();
    let mut upstreams = LoadBalancer::try_from_iter(config.upstreams)?;
    let mut lb = if config.healthcheck > 0 {
        log::info!("Enabling health check");
        let hc = health_check::TcpHealthCheck::new();
        upstreams.set_health_check(hc);
        upstreams.health_check_frequency = Some(Duration::from_secs(config.healthcheck));
        let background = background_service("health check", upstreams);
        let upstreams = background.task();
        server.add_service(background);
        http_proxy_service(
            &server.configuration,
            LB {
                alpn: config.alpn,
                lb: upstreams,
            },
        )
    } else {
        http_proxy_service(
            &server.configuration,
            LB {
                alpn: config.alpn,
                lb: Arc::new(upstreams),
            },
        )
    };
    match config.alpn {
        ALPN::H2 => {
            log::info!("Configuring proxy service use http2");
            if let Some(app_logic) = lb.app_logic_mut() {
                let mut http_server_options = HttpServerOptions::default();
                http_server_options.h2c = true;
                app_logic.server_options = Some(http_server_options);
                log::info!("Configured proxy service to use h2c");
            } else {
                log::warn!("Failed to get mutable reference to app logic...");
                log::warn!("Falling back to http1.x");
            }
        }
        _ => {
            log::info!("Configuring proxy service use http1.x");
        }
    }
    let bind = format!("{}:{}", config.host, config.port);
    log::info!("LB Server is listening on {bind}");
    lb.add_tcp(bind.as_str());
    server.add_service(lb);
    server.run_forever();
}
