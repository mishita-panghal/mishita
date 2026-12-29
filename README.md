# mishita — First Year Studio

[![CI (dev)](https://github.com/mishita-panghal/mishita/actions/workflows/ci-dev.yml/badge.svg?branch=dev)](https://github.com/mishita-panghal/mishita/actions/workflows/ci-dev.yml)
![Rust Edition 2024](https://img.shields.io/badge/Rust-Edition_2024-000000?logo=rust&logoColor=white)
![Maud 0.28](https://img.shields.io/badge/Templating-Maud_0.28-b83781)
![Cloudflare Workers & Pages](https://img.shields.io/badge/Hosting-Cloudflare_Workers_%2F_Pages-F38020?logo=cloudflare&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-247424)

**Tags:** `rust` · `maud` · `static-site-generator` · `ssg` · `toml` · `cloudflare-workers` · `cloudflare-pages` · `accessible-web` · `zero-js-build` · `keepsake`

A pure-Rust static site generator (`maud` + TOML content) built for **Mishita Panghal Chaudhary's 1st Birthday Keepsake Website**, featuring a handmade pinboard/scrapbook aesthetic and deployed on **Cloudflare**.

---

## Tech Stack

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Language & Runtime** | **Rust** (`Edition 2024`) | Zero-Node static build CLI (`check` + `build` commands) |
| **HTML Templating** | **`maud` `0.28`** | Compile-time checked HTML5 markup with automatic escaping |
| **Content & Validation** | **`toml` `1.2` + `serde` `1.0`** | Structured data in `content/site.toml` with ISO-date, quarter, URL, and asset-path checks |
| **Styling & Design** | **Modern Vanilla CSS** | White/cream pinboard bands, 3D pushpins, masking tape, CSS Grid/Flexbox, `clamp()`, logical properties, WCAG AA contrast, `prefers-reduced-motion`, and Forced Colors Mode support |
| **Typography** | **Self-hosted `Pixelify Sans` (WOFF2) + System Sans** | Local `400`/`500` WOFF2 fonts (`assets/fonts/`, SIL OFL) — zero third-party font tracking |
| **Client Interactivity** | **Progressive Vanilla JS** | Native `<dialog closedby="any">` lightbox (with pointer-bounds fallback), category/quarter filters, portrait sticker switcher, confetti burst, drag-or-tap birthday flower, and KV visit counter |
| **Edge Analytics (KV)** | **Cloudflare Pages Functions + Workers KV** | `functions/api/visits.js` tracks unique visitors and page views without IP/cookie PII |
| **Media & Artwork** | **EXIF-stripped WebP + Inline/Static SVGs** | Lightweight WebP baby photos (`< 100 KB` each, GPS/camera EXIF stripped) and custom paper-cut SVG keepsakes |
| **Privacy & Security** | **Generated Headers & Robots Rules** | `<meta name="robots" content="noindex, nofollow">`, `robots.txt`, and Cloudflare `_headers` (`X-Robots-Tag`, `X-Frame-Options: DENY`, `nosniff`, `Referrer-Policy`, `Permissions-Policy`) |
| **Hosting & CI** | **Cloudflare Workers Static Assets / Pages + GitHub Actions** | Global edge CDN delivery + automated `fmt`, `clippy`, `test`, and `build` checks on `dev` |

---

## Features

- **Studio Nursery Hero:** Paper-cut nursery illustration, live days-bright counter computed from `birth_date_iso`, and interactive confetti celebration button.
- **Keepsake Pinboard Gallery (`#gallery`):** Category-filterable pinned square cards with organic desktop tilt, 3D pushpins, margin doodles, and an accessible `<dialog>` lightbox (`Previous` / `Next` / `Close` + backdrop light-dismiss).
- **About & Taped Polaroid (`#story`):** Masking-taped portrait (supporting optional monochrome film treatment via `portrait_monochrome = true`), birth snapshot stats, and interactive color-coded persona tags that switch the portrait sticker and favorite note.
- **Twelve Little Months (`#milestones`):** Quarter-filterable (`M1–3`, `M4–6`, `M7–9`, `M10–12`) pinned milestone notes across her full first year.
- **Interactive Birthday Flower & Family Wishes (`#wishes`):** Drag or tap (keyboard-accessible) watering can that grows the birthday flower through 4 bloom stages with confetti, paired with family blessings and a custom `404.html`.

---

## Repository Structure

```text
mishita/
├── .github/workflows/ci-dev.yml  # CI checks (fmt, clippy, test, check, build) for `dev`
├── Cargo.toml                    # `mishita` crate manifest (maud, serde, toml, tempfile)
├── content/
│   └── site.toml                 # Editable baby profile, stats, milestones, gallery, wishes
├── assets/
│   ├── fonts/                    # Self-hosted Pixelify Sans WOFF2 + SIL Open Font License
│   ├── photos/                   # Optimized WebPs (month-01.webp, month-11.webp) & SVGs
│   ├── app.js                    # Progressive-enhancement lightbox, filters, confetti, plant & stats
│   └── styles.css                # Handmade studio pinboard theme & accessibility rules
├── functions/
│   └── api/
│       └── visits.js             # Cloudflare Pages Function + KV visitor & page-view counter
├── src/
│   ├── main.rs                   # CLI (`check` / `build`) + CWD-aware root path resolution
│   ├── model.rs                  # Typed TOML schema + validation rules
│   ├── render.rs                 # Maud HTML templates (`index.html`, `404.html`, OG tags)
│   └── static_files.rs           # Static asset copy + `robots.txt` & `_headers` generator
├── originals/                    # Gitignored local storage for raw camera photos
└── dist/                         # Gitignored generated site output deployed to Cloudflare
```

---

## Local Development

```bash
# Validate content/site.toml and verify all referenced assets exist
cargo run -- check

# Build static output into ./dist
cargo run -- build

# Formatting, lints, and unit/integration tests
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Preview locally
python3 -m http.server 4173 --directory dist
```

---

## Customizing Content & Optimizing Photos

1. Edit [content/site.toml](content/site.toml) to update birth details, milestones, favorites, gallery captions, and family wishes.
2. Convert new photos to **EXIF-stripped WebP** under `assets/photos/` (using dash-separated filenames like `month-02-smile.webp`) so personal metadata stays private and mobile pages stay fast:
   ```python
   from PIL import Image, ImageOps

   img = ImageOps.exif_transpose(Image.open("originals/RAW_PHOTO.jpg"))
   img.thumbnail((1200, 1200), Image.Resampling.LANCZOS)
   img.save("assets/photos/month-02-smile.webp", "WEBP", quality=84, method=6)
   ```
3. Optional config flags in [content/site.toml](content/site.toml):
   - `portrait_monochrome = true` under `[baby]` renders the taped polaroid in monochrome (set `false` for full color).
   - `base_url = "https://mishita.pages.dev"` under `[site]` emits absolute `og:image` link-preview URLs.
   - `noindex = true` under `[privacy]` blocks search engines via `<meta name="robots">`, `robots.txt`, and `X-Robots-Tag`.

---

## Cloudflare Deployment

### Option A: Cloudflare CLI (`cf`) from Local

```bash
npx -y cf auth login
npx -y cf deploy ./dist
```

### Option B: Auto-Deploy to Cloudflare Pages on Merge to `main` (GitHub Actions)

[.github/workflows/ci-dev.yml](.github/workflows/ci-dev.yml) runs `fmt`, `clippy`, `test`, `check`, and `build` on `dev` and `main`, and deploys `./dist` to Cloudflare Pages when pushed to `main`:

1. Create the Pages project once (in Cloudflare Dashboard → **Workers & Pages → Create → Pages → Direct Upload**, or via `npx -y wrangler pages project create mishita --production-branch=main`).
2. Add GitHub repository secrets (**Settings → Secrets and variables → Actions**):
   - `CLOUDFLARE_API_TOKEN` (Cloudflare API token with **Account → Cloudflare Pages → Edit**)
   - `CLOUDFLARE_ACCOUNT_ID`
3. *(Optional)* Add repository variable `CLOUDFLARE_PAGES_PROJECT` if your Pages project name is not `mishita`.
4. **KV Binding for Visitor & Page-View Counter:** In Cloudflare Dashboard → **Workers & Pages → `mishita` → Settings → Bindings**, bind your KV namespace (e.g., variable name `VISITS_KV`). `functions/api/visits.js` automatically detects `VISITS_KV` (or any bound KV namespace) and serves `/api/visits`.

---

## Branching Workflow & License

- Active development happens on **`dev`**; verified updates merge into **`main`** for production deployment.
- Licensed under the [MIT License](LICENSE).
