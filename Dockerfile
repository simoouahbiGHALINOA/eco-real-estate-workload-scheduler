FROM rust:1.85-alpine AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd --create-home eco
USER eco
COPY --from=build /src/target/release/eco-real-estate-workload-scheduler /app
ENTRYPOINT ["/app"]
