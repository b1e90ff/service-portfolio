# service-portfolio

The website behind [tat.systems](https://tat.systems): a personal portfolio whose pages are rendered on the server in Rust with Axum, Maud and Tailwind CSS. In the browser they turn into a three.js archipelago.

The repository is `service-portfolio`, the binary and the container image are `portfolio`, the Helm chart is `portfolio-service`.

- [Run Locally](#run-locally)
- [Deploy](#deploy)
- [Configure](#configure)
- [Develop](#develop)
- [Architecture](#architecture)
- [License](#license)

## Run Locally

Requires rustup, a C compiler, `make` and `curl`. `make run` fetches the standalone Tailwind binary on first use, builds the CSS and starts the server on http://localhost:3000.

```bash
make run
```

No configuration is needed. To change a setting, copy `.env.example` to `.env`, which the server reads at startup, and replace its `SMTP_FROM` and `SMTP_TO`: they name tat.systems mailboxes.

## Deploy

The image holds a statically linked binary on distroless: no shell, no package manager. Its default user is uid 10001. `/app/portfolio healthcheck` inside the container probes the running server.

### Docker Compose

`docker compose up -d --build` builds the image and runs it with a read-only root filesystem and without capabilities. Port 3000 is published on all interfaces. Compose passes on only the `.env` values that `docker-compose.yml` refers to. The contact form needs `SMTP_FROM` and `SMTP_TO` there, because Compose sets them to an empty string otherwise.

### Kubernetes

tat.systems runs on Kubernetes with Istio and the Gateway API. Each release publishes the image `ghcr.io/b1e90ff/portfolio` and the chart `oci://ghcr.io/b1e90ff/charts/portfolio-service` under the same version. Both, and the `web-service` and `istio-sidecar-configurator` charts the chart wraps, are private packages: pulling them takes a ghcr.io login with `read:packages`. Anywhere else, build the image from the `Dockerfile` and set the variables below.

The chart requires the Secret `portfolio-smtp-credentials`, which holds the `SMTP_*` variables, and labels the namespace for sidecar injection after the install, so the first pod starts without a sidecar. Image, route, public URL and client IP source come from `helm/values-production.yaml`, which holds the values for tat.systems only and pulls the image with the Secret `github-credentials`. Its route has no hostname and matches every host on the gateway.

### Releases

Releases are started by hand with the `release` workflow. semantic-release derives the version from the commits and updates the crate, the chart and the production image tag together.

## Configure

| Variable | Default | Description |
|---|---|---|
| `PORTFOLIO_BIND` | `0.0.0.0:3000` | IP address and port to listen on |
| `PORTFOLIO_BASE_URL` | `http://localhost:3000` | Public URL in canonical links, sitemap and OpenGraph. `NEXT_PUBLIC_BASE_URL` and `BASE_URL` are read when it is unset |
| `PORTFOLIO_LOCALES` | `en-US,de-DE` | Catalogues to load |
| `PORTFOLIO_DEFAULT_LOCALE` | `en-US` | Redirect target of `/`; must be one of `PORTFOLIO_LOCALES` |
| `PORTFOLIO_LOG` | `info,portfolio=debug,tower_http=info` | `tracing_subscriber` filter; image and Compose set `info,portfolio=info,tower_http=info` |
| `PORTFOLIO_CLIENT_IP_SOURCE` | `ConnectInfo` | Where the contact rate limit finds the client IP: an `axum-client-ip` [source name](https://docs.rs/axum-client-ip/1/axum_client_ip/enum.ClientIpSource.html). Behind a proxy, choose the source for a header only the outermost trusted proxy writes, such as `CfConnectingIp`; otherwise all visitors share one limit. Its value is trusted, so the port must be reachable only through that proxy. Without the header the form answers 500 |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | unset | Collector base URL for span export over OTLP/HTTP; `http://` only. `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` overrides it with a full URL, including `/v1/traces` |
| `OTEL_SERVICE_NAME` | `portfolio` | Service name on exported spans |
| `SMTP_HOST`, `SMTP_USERNAME`, `SMTP_PASSWORD` | unset | Mail server of the contact form. The form answers 503 while `SMTP_HOST` is empty or one of the three is unset |
| `SMTP_PORT` | `587` | |
| `SMTP_FROM`, `SMTP_TO` | `SMTP_USERNAME` | Sender and recipient address. Set both if the username is not a mail address; an empty or invalid address disables the form |
| `SMTP_USE_STARTTLS` | `true` | `false` selects implicit TLS, usually with port 465 |

## Develop

```bash
make check    # formatting, clippy, Rust and frontend unit tests
make e2e      # Playwright smoke tests, desktop and mobile
```

`make help` lists the other targets. The frontend tests need the Node version `package.json` names; before the first `make e2e`, run `npm ci && npx playwright install chromium`, on Linux with `--with-deps`. `scripts/smoke-image.sh <image>` starts a built image and checks that it serves pages and assets.

### Content

Page texts and project data live in `i18n/<locale>.json`. A new locale is a catalogue with the shape of `en-US.json` plus its code in `PORTFOLIO_LOCALES`. The meta keywords in `src/keywords.rs` and the country name in `src/view/schema.rs` fall back to English until the locale is added there.

### Vendored Assets

The site loads nothing from third parties. `scripts/vendor.sh` fetches three.js and the web fonts from npm against pinned hashes.

## Architecture

Every page is complete HTML, including its SEO metadata. `public/js/app.js` then loads the archipelago from `public/js/world/`, moves the camera to the island of the current route and turns `data-nav` links into in-place transitions. Without JavaScript or WebGL, or with the browser's data saver on, the same links are plain page loads.

The contact form posts to `/api/contact`, which validates the input, limits requests per client IP and sends the message by SMTP.

## License

The code is under the [Mozilla Public License 2.0](LICENSE). The texts in `i18n/`, the photos, the project images, the logo and the icons in `public/` are not covered by it; all rights reserved. Bundled assets keep their own licenses:

| Asset | Location | License |
|---|---|---|
| three.js | `public/vendor/` | MIT |
| Kenney Nature, Fantasy Town and Survival kits (subset) | `public/models/` | CC0 1.0 |
| Bricolage Grotesque, JetBrains Mono, Inter | `assets/fonts/` | OFL 1.1 |
| Feather icons (subset) | `src/view/icons.rs` | MIT |
| GitHub and LinkedIn logos | `src/view/icons.rs` | Trademarks of their owners |
