ARG RUST_IMAGE=rust:slim-bookworm

############################################
# Build stage
############################################
FROM ${RUST_IMAGE} AS build

WORKDIR /app

COPY . .

RUN cargo build --release

# Optional: pass the exact binary name with:
#   buildah bud --build-arg APP_NAME=my-binary ...
ARG APP_NAME=

RUN set -eu; \
    if [ -n "${APP_NAME}" ]; then \
        cp "target/release/${APP_NAME}" /app-binary; \
    else \
        BIN="$(find target/release \
            -maxdepth 1 \
            -type f \
            -executable \
            ! -name '*.so' \
            ! -name '*.d' \
            | head -n 1)"; \
        [ -n "${BIN}" ]; \
        cp "${BIN}" /app-binary; \
    fi; \
    chmod +x /app-binary

############################################
# Runtime stage
############################################
FROM debian:bookworm-slim

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates wget && \
    rm -rf /var/lib/apt/lists/*

RUN useradd --uid 1000 --create-home appuser

COPY --from=build /app-binary /usr/local/bin/app

USER appuser

ENTRYPOINT ["/usr/local/bin/app"]
