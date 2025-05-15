# Load Balancer



## Getting started

Use this when you need to load balance between multiple instances of your service. Currently, it supports HTTP and gRPC.

## Add your configuration

You can add your configuration in `.env` file.
Or you can add your configuration in environment variables.

`LB_HOST=0.0.0.0` is your serving host.

`LB_PORT=8000` is your serving port.

`LB_UPSTREAMS=0.0.0.0:8000,0.0.0.0:8001` are your upstreams.

`LB_ALPN=http2` is your Application-Layer Protocol Negotiation. Expected `h1` or `http1` or `http1.1` with HTTP and `h2` or `http2` with gRPC.

`LB_HEALTH_CHECK=0` is your health check. `0` is disabled health check, otherwise interval health check in seconds.
To make our load balancer more reliable, we would like to add some health checks to our upstream peers. 
That way if there is a peer that has gone down, we can quickly stop routing our traffic to that peer.
But this could add a small overheat to our server.

## Build and run with Docker

First, build base image with `docker build . -t rust-must:1.82.0 . -f Dockerfile.musl`

Second, build final image with `docker build . -t load-balancer .`

Then run the image with `docker run --rm -p8000:8000 load-balancer`
