# mishita_panghal_chaudhary

Pure Rust static site generator (`maud` + TOML content) for **Mishita Panghal Chaudhary's 1st Birthday Keepsake Website**, built to deploy on **Cloudflare Workers Static Assets**.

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
2. Add real photos to `assets/photos/` (prefer dash-separated filenames like `month-01.jpg`) and update the matching paths in [content/site.toml](content/site.toml).
3. Privacy defaults (`noindex = true`) emit `<meta name="robots" content="noindex, nofollow">`, `robots.txt` (`Disallow: /`), and `X-Robots-Tag: noindex, nofollow` in `_headers`.

## Cloudflare Deployment (Workers Static Assets)

When ready to publish `./dist` using Cloudflare's `cf` CLI:

```bash
npx -y cf auth login
npx -y cf deploy ./dist --name mishita-panghal-chaudhary
```
