# Project guide

## Purpose and current status

This repository contains a personal blog and portfolio, its CMS, and its
infrastructure configuration. The owner reports that the site is archived and
no longer live. Existing deployment files are not proof of running services.

Keep the project simple and low-cost. Do not restart, migrate, or deploy it
unless the user requests that work.

## Repository map

| Path | Responsibility |
| --- | --- |
| `apps/website/` | Leptos 0.8 frontend with Actix, server-side rendering, and browser WASM hydration. |
| `apps/frontend/` | Separate Dioxus 0.7 frontend workspace. |
| `apps/backoffice/` | Drupal 11 CMS, exported configuration, and custom integrations. |
| `ops/environment-setup/` | Docker Compose services and deployment hooks. |
| `ops/infrastructure/` | Terraform configuration for AWS and Cloudflare. |
| `ops/base_images/` | Reusable PHP and Rust container images. |
| `ops/healthchecks/` | Python service checks with Discord notifications. |
| `.github/workflows/` | Image publishing and infrastructure/deployment workflows. |

There is **no root Cargo workspace**. Run Rust commands from the correct app.
The website publishing workflow builds `apps/website`, not `apps/frontend`.
Do not assume that Dioxus has replaced Leptos or that both have feature parity.
Confirm the target frontend before making an ambiguous UI change.

The Dioxus workspace separates responsibilities into four packages:

- `web`: routes, layouts, and pages.
- `ui`: reusable UI components, assets, and styles.
- `api`: server endpoints and dependency setup.
- `content_core`: application logic plus Drupal and cache adapters.
  Despite its name, this is not a domain-only package.

## Application architecture

Both frontends use ports and adapters: application code defines contracts,
while adapters connect those contracts to the UI and external services.

```text
Page / route
    |
Server controller or endpoint
    |
Use case -> output port (Rust trait)
                 |
          Drupal repository
                 |
            Redis lookup
              /      \
            hit      miss
             |         |
          return   Drupal JSON:API
                       |
                  map and cache
```

- Keep business rules in `application/`, not in UI components.
- Keep Drupal payloads, HTTP calls, and response mapping in driven adapters.
- Use existing ports and value objects rather than adding parallel models.
- Preserve publication checks: article detail use cases reject unpublished content.
- Respect server/browser feature boundaries. Credentials and service clients
  belong on the server, not in browser bundles.
- Keep simple logic local. Add abstractions only when they improve clarity.

For a concrete example, follow the article controller, detail use case, and
Drupal repository under `apps/website/src/`.

## Contracts to preserve

- **Languages and routes:** the CMS supports English and Spanish. Leptos uses
  `/articles` and `/es/articulos`; Dioxus defines `/{lang}/articles` routes.
  Check each router before changing links, language switching, or redirects.
- **Cache availability:** Leptos propagates Redis errors. It does not silently
  fall back to Drupal when Redis is unavailable. Its connection uses TLS
  (`rediss://`), so plain Redis is not an equivalent setup.
- **Cache invalidation:** Drupal calls `POST /internal/cache/purge` with the
  `x-webhook-token` header. The server checks `WEBSITE_CACHE_PURGE_TOKEN`.
  An empty normalized path list clears the entire selected Redis database,
  including when all supplied paths are filtered out. Do not call it as a probe.

Check `apps/website/src/helpers/cache.rs`, the website's
`cache_purge_controller.rs`, and Drupal's custom `backoffice_integrations`
module before changing this integration.

## Local development and checks

These commands come from repository documentation or manifest/test structure.
They were **not executed during this analysis**; they are not a verified setup.

| Working directory | Command | Purpose |
| --- | --- | --- |
| `apps/website` | `LEPTOS_TAILWIND_VERSION="v4.1.18" cargo leptos watch` | Documented Leptos development command. |
| `apps/website` | `cargo test --lib --features ssr` | Rust library tests with server features. |
| `apps/website/end2end` | `npx playwright test` | Browser tests; needs a populated site on localhost:3000. |
| `apps/frontend/packages/web` | `dx serve` | Documented Dioxus development command. |
| `apps/frontend` | `cargo test -p content_core --features server` | Content core tests with server adapters. |

Before starting an app, check its manifest, installed toolchain, and service
configuration. Leptos enables nightly features. Its startup reads
`JSONAPI_BASE_URL`, `JSONAPI_USERNAME`, `JSONAPI_PASSWORD`, `WEBSITE_PUBLIC_URL`,
`WEBSITE_REDIS_HOST`, `WEBSITE_REDIS_PORT`, and `WEBSITE_REDIS_PASSWORD`.
Never copy credential values into documentation or logs.

For styles, edit `apps/website/style/main.css` or
`apps/frontend/packages/ui/input.css`, depending on the target app.
Do not hand-edit generated CSS or build output.

For behavior changes, reproduce the problem and add a focused regression test
when practical. Run relevant checks and report failures or missing prerequisites.
For documentation-only changes, check accuracy, paths, and the diff; a full
application build is not required. Never present static inspection as runtime proof.

## Working rules

- Identify the cause before proposing changes. Prefer application code or
  configuration fixes over infrastructure changes.
- Change only what the task needs. Preserve unrelated code, comments, formatting,
  local files, and backups. Do not upgrade dependencies as incidental cleanup.
- Use clear English for code, comments, and technical documentation. Preserve
  the existing language when extending localized content.
- Treat manifests, source, and workflow wiring as stronger evidence than stale
  README examples. The root README omits Dioxus; some frontend text is template content.
- Do not inspect secrets, database dumps, or Terraform state without a specific need.
- Do not run deployment hooks, Terraform apply, CMS imports, cache purges, or
  health monitors as routine validation. They can change data or contact external services.
- Remote access requires explicit authorization for the destination, operation,
  and credential/session. Available credentials do not grant permission.
- Do not commit, push, publish images, or deploy unless authorized. Use
  Conventional Commits without AI attribution when a commit is requested.
