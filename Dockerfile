FROM rust-musl:1.82.0 AS chef
WORKDIR app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS cacher
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

FROM chef AS builder
COPY . .
COPY --from=cacher /app/target target
RUN cargo build --release --all-features --target x86_64-unknown-linux-musl
RUN strip -s /app/target/x86_64-unknown-linux-musl/release/load-balancer

FROM gruebel/upx:latest AS compressor
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/load-balancer /app/load-balancer-compressed
RUN upx --best --lzma -o /app/load-balancer /app/load-balancer-compressed

FROM scratch AS runtime
WORKDIR app
ENV TZ=Asia/Ho_Chi_Minh \
    SSL_CERT_DIR=/etc/ssl/certs
COPY --from=chef /etc/ssl/certs /etc/ssl/certs
COPY --from=chef /usr/share/zoneinfo/Asia/Ho_Chi_Minh /usr/share/zoneinfo/Asia/Ho_Chi_Minh
COPY --from=compressor /app/load-balancer .
ENTRYPOINT ["./load-balancer"]