# portfolio

Server-side rendered personal portfolio built in Rust with Axum, Maud and Tailwind CSS v4.

- [How It Works](#how-it-works)
- [Frontend](#frontend)
- [Quick Start](#quick-start)
- [Helm Chart](#helm-chart)
- [Routes](#routes)
- [Configuration](#configuration)
- [Third-Party Assets](#third-party-assets)
- [Quality Gates](#quality-gates)

## How It Works

The server renders every page on each request from a typed JSON catalogue under `i18n/<locale>.json` and a Tailwind-compiled stylesheet. Locales are routed under `/<locale>/<path>` with the root redirecting to the configured default. SEO surfaces (sitemap, robots, site.webmanifest, hreflang, OpenGraph, JSON-LD) are emitted server-side per locale. The contact form posts to `/api/contact`, which validates input, rate-limits per IP, and delivers via SMTP through lettre.

## Frontend

Every route renders a complete page: an overview intro or a content panel, the island dock and the topbar with mood and language switchers. `public/js/app.js` then lazy-loads the three.js archipelago from `public/js/world/`, flies the camera to the island that belongs to the current route and turns `data-nav` links into in-place transitions: fetch the target page, fly, swap `main`, `pushState`. Project details open as a modal over the project list. Without WebGL or JavaScript the same links fall back to plain page loads over a CSS sky.

| Path | Contents |
|---|---|
| `public/js/world/engine.js` | Renderer, sky, lighting moods, camera rig, terrain |
| `public/js/world/buildings.js` | House, mast, shed, campfire, bridge and other structures |
| `public/js/world/dogs.js` | Dog models, steering, play and fetch behaviour |
| `public/js/world/walk.js` | Walkable areas, collision resolve, bridge height, detours |
| `public/js/world/nature.js` | Trees, tufts and procedural cliff rocks |
| `public/js/world/water.js` | Waterfalls and streams |
| `public/js/world/airship.js` | Circling airship |
| `public/js/world/props.js` | Re-exports the prop modules for scenes |
| `public/js/world/scenes.js` | Island compositions |
| `public/js/world/camera.js` | Island layout and camera framing (pure) |
| `public/js/world/world.js` | Flights, pins, picking |
| `styles/main.css` | Mood tokens and frosted-glass components |

## Quick Start

```bash
cp .env.example .env
make css
make run
```

Visit http://localhost:3000.

### Production

Single host with Docker:

```bash
docker compose up -d --build
```

Kubernetes via the bundled Helm chart:

```bash
helm install portfolio oci://ghcr.io/b1e90ff/charts/portfolio-service \
  -f helm/values-production.yaml
```

Both ship the same multi-stage image: non-root uid 10001, read-only rootfs, all caps dropped.

### Adding a Locale

Drop a new catalogue at `i18n/<locale>.json` mirroring the shape of `en-US.json`, then add the locale code to `PORTFOLIO_LOCALES`.

## Helm Chart

The `portfolio-service` Helm chart lives under `helm/` so the chart version, `appVersion` and the deployed image tag are bumped in lockstep with the Rust binary by a single `semantic-release` run. Each release publishes:

- `ghcr.io/b1e90ff/portfolio:<version>` — application image
- `ghcr.io/b1e90ff/charts/portfolio-service:<version>` — Helm chart

The chart wraps the generic `web-service` and `istio-sidecar-configurator` charts from `oci://ghcr.io/b1e90ff/charts`. Environment-specific overrides live in `helm/values-production.yaml`. CI runs `helm lint --strict` and renders both value files whenever anything under `helm/**` changes.

## Routes

| Path | Purpose |
|---|---|
| `/` | Redirect to `/<default-locale>` |
| `/<locale>` | Archipelago overview |
| `/<locale>/basecamp` | Introduction |
| `/<locale>/projects` | Project list |
| `/<locale>/projects/<id>` | Project list with the detail modal open |
| `/<locale>/about` | About |
| `/<locale>/experience` | Experience timeline |
| `/<locale>/contact` | Contact form |
| `/<locale>/privacy` · `/<locale>/impressum` | Legal pages |
| `POST /api/contact` | JSON submission, lettre SMTP |
| `GET /api/health` · `/healthz` | Liveness |
| `/sitemap.xml` · `/robots.txt` · `/site.webmanifest` | SEO endpoints |

## Configuration

| Variable | Required | Default | Description |
|---|---|---|---|
| `PORTFOLIO_BIND` | no | `0.0.0.0:3000` | Listen address |
| `PORTFOLIO_BASE_URL` | no | `http://localhost:3000` | Canonical URL used for OG, sitemap, hreflang |
| `PORTFOLIO_DEFAULT_LOCALE` | no | `en-US` | Redirect target for `/` |
| `PORTFOLIO_LOCALES` | no | `en-US,de-DE` | Comma-separated catalogues to load |
| `PORTFOLIO_LOG` | no | `info,portfolio=debug,tower_http=info` | `tracing_subscriber` filter |
| `PORTFOLIO_CLIENT_IP_SOURCE` | no | `ConnectInfo` | Client IP source for contact rate limiting: `ConnectInfo`, `CfConnectingIp`, `RightmostXForwardedFor`, `XEnvoyExternalAddress`, `XRealIp`, `TrueClientIp`. Set to the header the outermost trusted proxy writes; production uses `CfConnectingIp` |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | no | — | OTLP/HTTP collector base URL (`http://…:4318`); span export stays off while unset. `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` overrides it |
| `OTEL_SERVICE_NAME` | no | `portfolio` | Service name on exported spans |
| `SMTP_HOST` | for contact form | — | If unset, `/api/contact` returns 503 |
| `SMTP_PORT` | no | `587` | |
| `SMTP_USERNAME` | for contact form | — | |
| `SMTP_PASSWORD` | for contact form | — | |
| `SMTP_FROM` | no | `SMTP_USERNAME` | Sender mailbox |
| `SMTP_TO` | no | `SMTP_USERNAME` | Recipient mailbox |
| `SMTP_USE_STARTTLS` | no | `true` | Set `false` for implicit TLS on port 465 |

## Third-Party Assets

| Asset | Location | License |
|---|---|---|
| three.js 0.186.1 | `public/vendor/three-0.186.1/` | MIT |
| Kenney Nature, Fantasy Town and Survival kits (subset) | `public/models/` | CC0 1.0 |
| Bricolage Grotesque, JetBrains Mono | `assets/fonts/` | OFL 1.1 |
| Inter (OpenGraph cards) | `assets/fonts/` | OFL 1.1 |

`scripts/vendor.sh` re-fetches three.js and the web fonts from npm and verifies each tarball against its pinned sha512 integrity hash. All assets are self-hosted; the site makes no third-party requests.

## Quality Gates

```bash
make check    # fmt --check + clippy -D warnings + Rust tests + frontend unit tests
make e2e      # Playwright smoke tests against a local server (desktop + mobile)
```

Frontend unit tests run the browser modules under `node --test`; `tests/js/register.mjs` maps the `three` import map entries to `public/vendor`. First Playwright run locally: `npm ci && npx playwright install chromium`.

CI on every push and PR runs fmt, clippy, Rust tests, frontend unit tests, browser smoke tests, release build, cargo-audit, and a Docker build with a smoke test of the image.
