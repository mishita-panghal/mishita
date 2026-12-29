# mishita

Pure Rust static site generator (`maud` + TOML content) for **Mishita Panghal Chaudhary's 1st Birthday Keepsake Website**, built to deploy on **Cloudflare** (Workers Static Assets or Pages).

## Local Development

```bash
# Validate content/site.toml and asset paths
cargo run -- check

# Build static files into ./dist
cargo run -- build

# Run tests, clippy, and formatting checks
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

To preview locally:

```bash
python3 -m http.server 4173 --directory dist
```

## Customizing Content & Photos

1. Edit [content/site.toml](content/site.toml) to update birth details, first-year favorites, monthly milestones, gallery items, and family wishes.
2. Add real photos to `assets/photos/` (prefer dash-separated filenames like `month-02-smile.webp`) and update the matching paths in [content/site.toml](content/site.toml).
3. Toggle `portrait_monochrome = true` under `[baby]` for the monochrome taped-polaroid aesthetic (or `false` for full color).
4. Optional `base_url` under `[site]` (e.g. `base_url = "https://mishita.pages.dev"`) emits absolute `og:image` share preview URLs.
5. Privacy defaults (`noindex = true`) emit `<meta name="robots" content="noindex, nofollow">`, `robots.txt` (`Disallow: /`), and `X-Robots-Tag: noindex, nofollow` in `_headers`.

## Cloudflare Deployment

### Option A: CLI Deploy (Workers Static Assets)

```bash
npx -y cf auth login
npx -y cf deploy ./dist
```

### Option B: Cloudflare Pages / Workers Builds (from `main`)

- **Build command:**
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y && "$HOME/.cargo/bin/cargo" run -- build
  ```
- **Pages Build output directory:** `dist`
- **Workers Builds Deploy command:**
  ```bash
  npx wrangler deploy --assets=./dist --name=mishita --compatibility-date=2026-12-28
  ```
