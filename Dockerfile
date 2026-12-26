FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0 AS css
WORKDIR /build

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/*

COPY scripts/tailwind.sh scripts/
RUN scripts/tailwind.sh --help > /dev/null

COPY styles styles
COPY public/js public/js
COPY src src
RUN scripts/tailwind.sh -i styles/main.css -o main.css --minify


FROM rust:1.100-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS builder
WORKDIR /build

COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
 && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --locked

COPY assets/fonts/*.ttf assets/fonts/
COPY src src
# Cargo compares mtimes, and the copied sources are older than the stub build.
RUN touch src/main.rs && cargo build --release --locked


FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5 AS runtime
WORKDIR /app

ENV PORTFOLIO_BIND=0.0.0.0:3000 \
    PORTFOLIO_LOG=info,portfolio=info,tower_http=info \
    RUST_BACKTRACE=1

COPY --chmod=755 assets/fonts/*.woff2 assets/fonts/*.txt assets/fonts/
COPY --chmod=755 public public
COPY --chmod=755 i18n i18n
COPY --from=css /build/main.css public/css/main.css
COPY --from=builder /build/target/release/portfolio portfolio

USER 10001:10001
EXPOSE 3000

ENTRYPOINT ["/app/portfolio"]
