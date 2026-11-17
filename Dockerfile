FROM rust:slim-bookworm AS builder
ARG SCHEMA_PATH="/build/rcal/schema"
ARG SCHEMA_NAME="UCI_Minimal_v2_5_0.xsd"

WORKDIR /build
COPY rcal .
WORKDIR /build/rcal
RUN --mount=type=cache,target=./target --mount=type=bind,source=${SCHEMA_PATH},target=/build/rcal/schemas RCAL_SCHEMA_PATH=/build/rcal/schemas/${SCHEMA_NAME} cargo build --release --bins --all-features

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /build/rcal/target/release/asb_dump /app/asb_dump
COPY --from=builder /build/rcal/target/release/asb_view /app/asb_view
COPY --from=builder /build/rcal/target/release/cal_bridge /app/cal_bridge
ENV RCAL_CALCONFIG_PATH=/app/CALConfig.toml
