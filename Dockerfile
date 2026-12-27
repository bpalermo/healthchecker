# syntax=docker/dockerfile:1
# rust:1.100.1-slim-trixie
FROM --platform=$BUILDPLATFORM rust@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e AS build-env
ARG TARGETARCH
COPY tools/platform.sh /
WORKDIR /app
COPY Cargo.* .
COPY .cargo .cargo
RUN /platform.sh && \
    rustup target add $(cat /.platform)
RUN --mount=type=cache,target=/root/.cargo \
    cargo fetch --locked --target $(cat /.platform)

COPY src src
RUN --mount=type=cache,target=/root/.cargo \
    cargo build --locked --release --target $(cat /.platform)
RUN mkdir -p /app/target/release && \
    mv /app/target/$(cat /.platform)/release/healthchecker /app/target/release/healthchecker

# gcr.io/distroless/static-debian13:nonroot
FROM gcr.io/distroless/static-debian13@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
COPY --from=build-env /app/target/release/healthchecker /usr/local/bin/
# Path used up to v1.1.0
COPY --from=build-env /app/target/release/healthchecker /
ENTRYPOINT ["/usr/local/bin/healthchecker"]
