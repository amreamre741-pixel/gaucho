FROM rust:1.83-slim AS builder
WORKDIR /app
COPY rust/Cargo.toml rust/Cargo.lock* ./rust/
COPY rust/src ./rust/src
RUN cargo build --release --manifest-path rust/Cargo.toml

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/rust/target/release/gaucho-server /usr/local/bin/twin-city-legends
COPY data ./data

ENV CQ2_BIND_HOST=0.0.0.0
ENV CQ2_DATA=/app/data
ENV CQ2_GM=youcefdz
ENV CQ2_TZ=1
ENV TCL_SERVER_NAME="Twin City Legends"
ENV TCL_EXP_RATE=10
ENV TCL_GOLD_RATE=5
ENV TCL_ADMIN_KEY=youcefdz2026

EXPOSE 8020 5816 9528
CMD ["/usr/local/bin/twin-city-legends"]
