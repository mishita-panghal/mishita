use std::collections::BTreeSet;

use maud::{DOCTYPE, Html, html};

use crate::model::SiteConfig;

const CARD_TILTS: [&str; 6] = [
    "-0.85deg", "1.05deg", "-0.55deg", "0.9deg", "-1.1deg", "0.7deg",
];
const TAG_ACCENTS: [&str; 4] = ["pink", "gold", "green", "blue"];

/// Renders the main keepsake page (`index.html`).
pub fn render_index(site: &SiteConfig) -> String {
    let categories: BTreeSet<&str> = site.gallery.iter().map(|g| g.category.as_str()).collect();

    let markup = html! {
        (DOCTYPE)
        html lang="en" {
            (render_head(&site.site.title, site))
            body {
                a href="#main-content" class="skip-link visually-hidden" { "Skip to content" }

                header class="studio-chrome" {
                    div class="chrome-inner" {
                        a href="#top" class="studio-home-link" aria-label=(format!("{} home", site.baby.nickname)) {
                            (sketch_house_svg())
                        }
                        nav aria-label="Primary" class="studio-nav" {
                            ul role="list" class="studio-nav-list" {
                                li {
                                    a href="#gallery" class="nav-scribble nav-scribble-underline" {
                                        "gallery"
                                        (scribble_underline_svg())
                                    }
                                }
                                li {
                                    a href="#story" class="nav-scribble nav-scribble-oval" {
                                        "story"
                                        (scribble_oval_svg())
                                    }
                                }
                                li {
                                    a href="#milestones" class="nav-scribble nav-scribble-swoosh" {
                                        "12 months"
                                        (scribble_swoosh_svg())
                                    }
                                }
                                li {
                                    a href="#wishes" class="nav-scribble nav-scribble-underline" {
                                        "wishes"
                                        (scribble_underline_svg())
                                    }
                                }
                            }
                        }
                    }
                }

                main id="top" {
                    /* 1. White Studio Hero (#home equivalent) */
                    section class="band band-white hero-band" aria-labelledby="main-content" {
                        div class="studio-container hero-stage" {
                            figure class="hero-collage" {
                                img
                                    src=(format!("/{}", site.baby.hero_image))
                                    alt=(site.baby.hero_image_alt)
                                    width="840"
                                    height="526"
                                    fetchpriority="high";
                            }
                            h1 id="main-content" tabindex="-1" class="hero-greeting" {
                                (site.baby.hero_greeting)
                            }
                            p class="hero-meta" {
                                span { (site.baby.full_name) }
                                " · "
                                span id="age-counter" data-birth-date=(site.baby.birth_date_iso) {
                                    (site.baby.birth_date_display)
                                }
                                " · "
                                button type="button" id="celebrate-btn" class="inline-celebrate-btn" {
                                    "send birthday confetti"
                                }
                            }
                            p id="celebrate-status" class="celebrate-status" aria-live="polite" {}

                            a href="#gallery" class="scroll-cue" aria-label="Scroll to keepsake pinboard" {
                                (scroll_chevrons_svg())
                            }
                        }
                    }

                    /* 2. Cream Pinboard Keepsake Gallery (#projects equivalent) */
                    section id="gallery" class="band band-cream pinboard-band" aria-labelledby="gallery-heading" {
                        div class="studio-container" {
                            div class="section-head-row" {
                                h2 id="gallery-heading" class="pixel-heading" { "keepsake pinboard" }
                                div class="filter-bar" role="group" aria-label="Filter gallery by category" {
                                    button type="button" class="pixel-chip is-active" data-gallery-filter="all" aria-pressed="true" {
                                        "all"
                                    }
                                    @for cat in &categories {
                                        button type="button" class="pixel-chip" data-gallery-filter=(cat) aria-pressed="false" {
                                            (cat.to_lowercase())
                                        }
                                    }
                                }
                            }

                            ul role="list" class="pinboard-grid" id="gallery-list" {
                                @for (idx, item) in site.gallery.iter().enumerate() {
                                    @let tilt = CARD_TILTS[idx % CARD_TILTS.len()];
                                    li class="pinned-slot" data-category=(item.category) style=(format!("--card-tilt: {tilt};")) {
                                        button
                                            type="button"
                                            class="pinned-card"
                                            data-lightbox-index=(idx)
                                            data-src=(format!("/{}", item.image))
                                            data-alt=(item.alt)
                                            data-title=(item.title)
                                            data-caption=(item.caption)
                                            data-date=(item.date_label)
                                        {
                                            span class="pushpin" aria-hidden="true" {}
                                            span class="pinned-paper" {
                                                img
                                                    src=(format!("/{}", item.image))
                                                    alt=(item.alt)
                                                    width="480"
                                                    height="360"
                                                    loading="lazy";
                                            }
                                            span class="pinned-meta" {
                                                span class="meta-title" { (item.title.to_uppercase()) }
                                                span class="meta-cat" { (item.date_label.to_uppercase()) }
                                            }
                                        }
                                    }
                                }
                            }

                            div class="pinboard-footer-doodles" {
                                (doodle_creature_svg())
                                p class="pixel-cue-text" { "tap any pinned card · scroll for her story" }
                                (doodle_snail_house_svg())
                            }
                        }
                    }

                    /* 3. White Editorial About & Taped Polaroid (#about equivalent) */
                    section id="story" class="band band-white about-band" aria-labelledby="story-heading" {
                        div class="studio-container about-grid" {
                            div class="polaroid-column" {
                                figure class="taped-polaroid" {
                                    span class="masking-tape" aria-hidden="true" {}
                                    div class="polaroid-frame" {
                                        @let portrait_class = if site.baby.portrait_monochrome { "polaroid-monochrome" } else { "" };
                                        img
                                            class=(portrait_class)
                                            src=(format!("/{}", site.baby.portrait_image))
                                            alt=(site.baby.portrait_image_alt)
                                            width="480"
                                            height="540"
                                            loading="lazy";
                                        span id="portrait-sticker" class="portrait-sticker sticker-0" aria-hidden="true" {
                                            (sticker_crown_svg())
                                        }
                                    }
                                    figcaption class="polaroid-caption" {
                                        (site.baby.nickname)
                                        " · "
                                        (site.baby.birthday_badge)
                                    }
                                }
                            }

                            div class="editorial-column" {
                                h2 id="story-heading" class="pixel-heading" { "about mishita" }
                                p class="editorial-copy" { (site.baby.story_intro) }
                                p class="editorial-copy" {
                                    strong { (site.baby.full_name) }
                                    " — "
                                    (site.baby.name_meaning)
                                }

                                dl class="studio-stats" {
                                    @for stat in &site.birth_stats {
                                        div class="studio-stat-item" {
                                            dt { (stat.label.to_uppercase()) }
                                            dd {
                                                strong { (stat.value) }
                                                span { (stat.detail) }
                                            }
                                        }
                                    }
                                }

                                p class="editorial-lead-tag" {
                                    "By day she's growing fast, and her favorite little titles are..."
                                }

                                div class="persona-tags" role="group" aria-label="Favorite baby personas" {
                                    @for (idx, fav) in site.favorites.iter().enumerate() {
                                        @let color_class = TAG_ACCENTS[idx % TAG_ACCENTS.len()];
                                        @let pressed = if idx == 0 { "true" } else { "false" };
                                        @let active_cls = if idx == 0 { "persona-tag is-selected" } else { "persona-tag" };
                                        button
                                            type="button"
                                            class=(format!("{active_cls} tag-{color_class}"))
                                            data-persona-index=(idx)
                                            data-persona-item=(fav.item)
                                            data-persona-note=(fav.note)
                                            aria-pressed=(pressed)
                                        {
                                            (fav.category)
                                        }
                                    }
                                }

                                @if let Some(first_fav) = site.favorites.first() {
                                    p id="persona-detail" class="persona-detail" aria-live="polite" {
                                        strong { (first_fav.item) }
                                        " — "
                                        (first_fav.note)
                                    }
                                }
                            }
                        }

                        div class="center-cue" {
                            a href="#milestones" class="scroll-cue" aria-label="Scroll to 12-month milestones" {
                                (scroll_chevrons_svg())
                            }
                        }
                    }

                    /* 4. Cream 12-Month Pinboard Timeline */
                    section id="milestones" class="band band-cream pinboard-band" aria-labelledby="milestones-heading" {
                        div class="studio-container" {
                            div class="section-head-row" {
                                h2 id="milestones-heading" class="pixel-heading" { "twelve little months" }
                                div class="filter-bar" role="group" aria-label="Filter milestones by quarter" {
                                    button type="button" class="pixel-chip is-active" data-milestone-filter="all" aria-pressed="true" {
                                        "all 12"
                                    }
                                    button type="button" class="pixel-chip" data-milestone-filter="1" aria-pressed="false" {
                                        "m1–3"
                                    }
                                    button type="button" class="pixel-chip" data-milestone-filter="2" aria-pressed="false" {
                                        "m4–6"
                                    }
                                    button type="button" class="pixel-chip" data-milestone-filter="3" aria-pressed="false" {
                                        "m7–9"
                                    }
                                    button type="button" class="pixel-chip" data-milestone-filter="4" aria-pressed="false" {
                                        "m10–12"
                                    }
                                }
                            }

                            ol role="list" class="milestone-pinboard" id="milestone-list" {
                                @for (idx, milestone) in site.milestones.iter().enumerate() {
                                    @let tilt = CARD_TILTS[idx % CARD_TILTS.len()];
                                    @let pin_tone = TAG_ACCENTS[(milestone.quarter as usize).saturating_sub(1) % TAG_ACCENTS.len()];
                                    li
                                        class="milestone-note"
                                        data-quarter=(milestone.quarter)
                                        style=(format!("--card-tilt: {tilt};"))
                                    {
                                        span class=(format!("pushpin pushpin-{pin_tone}")) aria-hidden="true" {}
                                        div class="note-body" {
                                            div class="note-header" {
                                                span class="meta-title" { (format!("M{:02} · {}", milestone.month, milestone.badge.to_uppercase())) }
                                                span class="meta-cat" { (milestone.date_label.to_uppercase()) }
                                            }
                                            h3 class="note-title" { (milestone.title) }
                                            p class="note-copy" { (milestone.highlight) }
                                        }
                                    }
                                }
                            }

                            div class="center-cue" {
                                a href="#wishes" class="scroll-cue" aria-label="Scroll to birthday flower and wishes" {
                                    (scroll_chevrons_svg())
                                }
                            }
                        }
                    }

                    /* 5. White Interactive Plant + Wishes Closing (#contact equivalent) */
                    section id="wishes" class="band band-white closing-band" aria-labelledby="wishes-heading" {
                        div class="studio-container closing-stage" {
                            h2 id="wishes-heading" class="pixel-heading closing-heading" {
                                "water mishita's birthday flower!"
                            }

                            div class="plant-playground" id="plant-playground" {
                                div class="plant-pot-wrap" id="plant-dropzone" {
                                    div id="birthday-plant" class="birthday-plant stage-1" data-stage="1" {
                                        (birthday_plant_svg())
                                    }
                                    p id="plant-stage-label" class="plant-stage-label" aria-live="polite" {
                                        "bloom stage 1 of 4 — tap or drag the watering can"
                                    }
                                }

                                div class="watering-area" {
                                    (curved_arrow_svg())
                                    button
                                        type="button"
                                        id="watering-can-btn"
                                        class="watering-can-btn"
                                        aria-describedby="plant-stage-label"
                                    {
                                        (watering_can_svg())
                                        span class="pick-me-label" { "drag or tap me" }
                                    }
                                }
                            }

                            ul role="list" class="wishes-notes" {
                                @for wish in &site.wishes {
                                    li class="wish-note" {
                                        blockquote {
                                            p { (wish.message) }
                                        }
                                        p class="wish-byline" {
                                            strong { (wish.author) }
                                            " · "
                                            span { (wish.relation) }
                                        }
                                    }
                                }
                            }

                            p class="closing-blurb" { (site.site.footer_note) }

                            nav aria-label="Quick sections" class="color-links" {
                                a href="#top" class="color-link link-green" { "home" }
                                a href="#gallery" class="color-link link-pink" { "gallery" }
                                a href="#story" class="color-link link-blue" { "story" }
                                a href="#milestones" class="color-link link-red" { "12 months" }
                            }
                        }
                    }
                }

                footer class="studio-footer" {
                    div class="studio-container footer-stack" {
                        div id="visit-stats" class="visit-stats" aria-label="Studio visit counter" hidden {
                            p class="visit-stat-pill" {
                                span class="visit-stat-label" { "VISITORS" }
                                strong id="visitor-count" class="visit-stat-value" { "0" }
                            }
                            span class="visit-stat-dot" aria-hidden="true" { "·" }
                            p class="visit-stat-pill" {
                                span class="visit-stat-label" { "PAGE VIEWS" }
                                strong id="pageview-count" class="visit-stat-value" { "0" }
                            }
                        }
                        p { "built with rust + maud · cloudflare pages" }
                    }
                }

                dialog
                    id="gallery-lightbox"
                    class="lightbox"
                    closedby="any"
                    aria-labelledby="lightbox-title"
                {
                    div class="lightbox-surface" {
                        span class="masking-tape lightbox-tape" aria-hidden="true" {}
                        div class="lightbox-header" {
                            div {
                                p id="lightbox-date" class="meta-cat" {}
                                h1 id="lightbox-title" class="lightbox-title" { "Keepsake Preview" }
                            }
                            form method="dialog" {
                                button type="submit" class="pixel-chip" autofocus {
                                    "close"
                                }
                            }
                        }
                        figure class="lightbox-figure" {
                            img id="lightbox-image" src="" alt="" width="640" height="480";
                            figcaption id="lightbox-caption" class="lightbox-caption" {}
                        }
                        div class="lightbox-controls" {
                            button type="button" id="lightbox-prev" class="pixel-chip" {
                                "previous"
                            }
                            button type="button" id="lightbox-next" class="pixel-chip" {
                                "next"
                            }
                        }
                    }
                }

                canvas id="confetti-canvas" class="confetti-layer" aria-hidden="true" {}
                script src="/assets/app.js" defer {}
            }
        }
    };

    markup.into_string()
}

/// Renders a friendly `404.html` page matching the studio style.
pub fn render_not_found(site: &SiteConfig) -> String {
    let page_title = format!("not found | {}", site.baby.nickname);
    let markup = html! {
        (DOCTYPE)
        html lang="en" {
            (render_head(&page_title, site))
            body class="not-found-body" {
                main class="not-found-card" {
                    span class="pushpin" aria-hidden="true" {}
                    (sketch_house_svg())
                    h1 class="pixel-heading" { "oops — this pinboard note wandered off!" }
                    p class="editorial-copy" {
                        "We couldn't find that page, but "
                        (site.baby.full_name)
                        "'s first-year studio is right back home."
                    }
                    a href="/" class="pixel-chip is-active" { "back to studio home" }
                }
            }
        }
    };
    markup.into_string()
}

fn og_image_url(site: &SiteConfig) -> String {
    let rel = format!("/{}", site.baby.hero_image.trim_start_matches('/'));
    match site
        .site
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(base) => format!("{}{}", base.trim_end_matches('/'), rel),
        None => rel,
    }
}

fn render_head(title: &str, site: &SiteConfig) -> Html {
    let og_image = og_image_url(site);
    html! {
        head {
            meta charset="utf-8";
            meta name="viewport" content="width=device-width, initial-scale=1.0";
            title { (title) }
            meta name="description" content=(site.site.description);
            @if site.privacy.noindex {
                meta name="robots" content="noindex, nofollow";
            }
            meta property="og:title" content=(title);
            meta property="og:description" content=(site.site.description);
            meta property="og:type" content="website";
            meta property="og:image" content=(og_image);
            meta property="og:image:alt" content=(site.baby.hero_image_alt);
            meta name="twitter:card" content="summary_large_image";
            meta name="theme-color" content="#ffffff";
            link rel="icon" type="image/svg+xml" href=(format!("/{}", site.baby.hero_image));
            link rel="stylesheet" href="/assets/styles.css";
        }
    }
}

fn sketch_house_svg() -> Html {
    html! {
        svg class="sketch-house" aria-hidden="true" viewBox="0 0 64 56" width="44" height="38" {
            path d="M8 50V24L24 8l14 14v28H8z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" {}
            path d="M38 22h18v28H38" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" {}
            rect x="19" y="34" width="9" height="16" fill="none" stroke="currentColor" stroke-width="1.8" {}
            rect x="43" y="29" width="7" height="7" fill="none" stroke="currentColor" stroke-width="1.8" {}
            circle cx="24" cy="19" r="2.2" fill="currentColor" {}
        }
    }
}

fn scribble_underline_svg() -> Html {
    html! {
        svg class="scribble-art" aria-hidden="true" viewBox="0 0 110 22" {
            path d="M4 12c28-5 74-7 100-2-22 6-52 8-76 6 18 2 44 2 62 0" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" {}
        }
    }
}

fn scribble_oval_svg() -> Html {
    html! {
        svg class="scribble-art scribble-oval-art" aria-hidden="true" viewBox="0 0 120 42" {
            ellipse cx="60" cy="21" rx="54" ry="15" transform="rotate(-4 60 21)" fill="none" stroke="currentColor" stroke-width="1.8" {}
        }
    }
}

fn scribble_swoosh_svg() -> Html {
    html! {
        svg class="scribble-art" aria-hidden="true" viewBox="0 0 110 24" {
            path d="M6 10c24 8 68 8 98 2M44 16c-3 4 4 6 6 1" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" {}
        }
    }
}

fn scroll_chevrons_svg() -> Html {
    html! {
        svg class="scroll-chevrons" aria-hidden="true" viewBox="0 0 68 20" width="54" height="16" {
            path d="M6 4l6 11 6-11M28 4l6 11 6-11M50 4l6 11 6-11" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {}
        }
    }
}

fn doodle_creature_svg() -> Html {
    html! {
        svg class="margin-doodle" aria-hidden="true" viewBox="0 0 130 110" width="96" height="82" {
            path d="M44 48c-16-24-38-14-32 4 4 12 22 10 20-2-2-8-12-6-10 0" fill="none" stroke="#d9872b" stroke-width="2" stroke-linecap="round" {}
            path d="M78 48c16-24 38-14 32 4-4 12-22 10-20-2 2-8 12-6 10 0" fill="none" stroke="#d9872b" stroke-width="2" stroke-linecap="round" {}
            path d="M42 54c0-14 38-14 38 0v32H68v-14H54v14H42V54z" fill="none" stroke="#d9872b" stroke-width="2" stroke-linejoin="round" {}
            circle cx="56" cy="56" r="2.2" fill="#d9872b" {}
            circle cx="67" cy="56" r="2.2" fill="#d9872b" {}
        }
    }
}

fn doodle_snail_house_svg() -> Html {
    html! {
        svg class="margin-doodle" aria-hidden="true" viewBox="0 0 140 110" width="106" height="84" {
            path d="M22 86c16 4 68 4 86 0 10-3 14-12 6-14-8-2-12 8-22 8-14 0-18-8-38-8-18 0-24 8-32 14z" fill="none" stroke="#287dc6" stroke-width="2" stroke-linejoin="round" {}
            path d="M104 68l10-16M110 70l14-10" fill="none" stroke="#287dc6" stroke-width="2" stroke-linecap="round" {}
            path d="M44 72V42l14-14 14 14v30z" fill="none" stroke="#287dc6" stroke-width="2" stroke-linejoin="round" {}
            path d="M72 72V48l12-10 12 10v24z" fill="none" stroke="#287dc6" stroke-width="2" stroke-linejoin="round" {}
            rect x="54" y="48" width="8" height="10" fill="none" stroke="#287dc6" stroke-width="1.6" {}
            rect x="80" y="54" width="7" height="8" fill="none" stroke="#287dc6" stroke-width="1.6" {}
        }
    }
}

fn sticker_crown_svg() -> Html {
    html! {
        svg viewBox="0 0 110 76" width="110" height="76" {
            path d="M12 62L6 20l26 18 23-28 23 28 26-18-6 42z" fill="#f6cf78" stroke="#2b2620" stroke-width="3" stroke-linejoin="round" {}
            circle cx="55" cy="12" r="5" fill="#e45faa" stroke="#2b2620" stroke-width="2.5" {}
            circle cx="30" cy="48" r="4" fill="#287dc6" {}
            circle cx="55" cy="44" r="5" fill="#db1b1b" {}
            circle cx="80" cy="48" r="4" fill="#2e8c2e" {}
        }
    }
}

fn birthday_plant_svg() -> Html {
    html! {
        svg viewBox="0 0 280 280" width="260" height="260" aria-hidden="true" {
            /* Golden textured vase */
            path d="M104 186c-22 18-24 64 2 76h68c26-12 24-58 2-76h-72z" fill="#f0b949" stroke="#2b2620" stroke-width="2.5" stroke-linejoin="round" {}
            path d="M114 186v10M126 186v10M138 186v10M150 186v10M162 186v10" stroke="#ffffff" stroke-width="2" stroke-linecap="round" {}

            /* Stage 1: Base sprout & small leaf */
            g class="plant-layer plant-stage-1" {
                path d="M140 186c-2-30-6-54-18-76" fill="none" stroke="#2e8c2e" stroke-width="4" stroke-linecap="round" {}
                path d="M122 110c-18-8-34 2-32 16 14 4 28-4 32-16z" fill="#2e8c2e" stroke="#2b2620" stroke-width="2" {}
                path d="M140 186c8-24 20-40 34-54" fill="none" stroke="#2e8c2e" stroke-width="3.5" stroke-linecap="round" {}
                path d="M174 132c16-4 26 8 18 18-12 2-20-6-18-18z" fill="#46a346" stroke="#2b2620" stroke-width="2" {}
            }

            /* Stage 2: Taller stems & buds */
            g class="plant-layer plant-stage-2" {
                path d="M140 186c0-44 2-82 0-112" fill="none" stroke="#7a5738" stroke-width="3.5" stroke-linecap="round" {}
                path d="M140 52c8 12 8 24 0 30-8-6-8-18 0-30z" fill="#f0b949" stroke="#2b2620" stroke-width="2" {}
                path d="M132 186c-24-12-46-10-62-2" fill="none" stroke="#7a5738" stroke-width="3" stroke-linecap="round" {}
                path d="M70 184c-14-6-20 4-14 14 10 2 18-4 14-14z" fill="#db1b1b" stroke="#2b2620" stroke-width="2" {}
            }

            /* Stage 3: Pink & blue blooms */
            g class="plant-layer plant-stage-3" {
                path d="M148 186c16-34 36-52 58-46" fill="none" stroke="#8a725a" stroke-width="3" stroke-linecap="round" {}
                circle cx="212" cy="142" r="14" fill="#e45faa" stroke="#2b2620" stroke-width="2" {}
                circle cx="212" cy="142" r="5" fill="#f6cf78" {}
                path d="M134 186c-10-42-28-72-46-88" fill="none" stroke="#2e8c2e" stroke-width="3" stroke-linecap="round" {}
                circle cx="84" cy="94" r="13" fill="#287dc6" stroke="#2b2620" stroke-width="2" {}
                circle cx="84" cy="94" r="4.5" fill="#ffffff" {}
            }

            /* Stage 4: Full 1st birthday star crown bloom */
            g class="plant-layer plant-stage-4" {
                path d="M140 24l6 14 15 5-15 5-6 14-6-14-15-5 15-5z" fill="#f6cf78" stroke="#2b2620" stroke-width="2" {}
                circle cx="110" cy="64" r="5" fill="#e45faa" {}
                circle cx="172" cy="66" r="5" fill="#287dc6" {}
                circle cx="192" cy="104" r="4.5" fill="#db1b1b" {}
                circle cx="94" cy="138" r="4.5" fill="#f0b949" {}
            }
        }
    }
}

fn curved_arrow_svg() -> Html {
    html! {
        svg class="curved-arrow" aria-hidden="true" viewBox="0 0 130 130" width="110" height="110" {
            path d="M12 16c68 0 102 44 82 98" fill="none" stroke="#2b2620" stroke-width="2" stroke-linecap="round" {}
            path d="M88 102l6 13 12-6" fill="none" stroke="#2b2620" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" {}
        }
    }
}

fn watering_can_svg() -> Html {
    html! {
        svg class="watering-can-svg" aria-hidden="true" viewBox="0 0 150 110" width="132" height="96" {
            path d="M56 44L14 34" fill="none" stroke="#287dc6" stroke-width="7" stroke-linecap="round" {}
            path d="M12 31l7 8" stroke="#287dc6" stroke-width="4" stroke-linecap="round" {}
            path d="M54 34h46l8 58H48z" fill="#287dc6" stroke="#2b2620" stroke-width="2.5" stroke-linejoin="round" {}
            path d="M100 38c24-2 30 34 6 42" fill="none" stroke="#287dc6" stroke-width="6" stroke-linecap="round" {}
            path d="M62 74v10M72 74v10M82 74v10M92 74v10" stroke="#ffffff" stroke-width="3" stroke-linecap="round" {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    fn load_sample_site() -> SiteConfig {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let raw = fs::read_to_string(root.join("content/site.toml")).expect("site.toml");
        SiteConfig::from_toml_str(&raw).expect("valid site.toml")
    }

    #[test]
    fn render_index_escapes_html_in_toml_fields() {
        let mut site = load_sample_site();
        site.baby.story_intro = r#"<script>alert("xss")</script> & hugs"#.to_string();

        let html = render_index(&site);
        assert!(!html.contains("<script>alert"));
        assert!(html.contains("&lt;script&gt;alert(&quot;xss&quot;)&lt;/script&gt; &amp; hugs"));
    }

    #[test]
    fn render_index_sets_lcp_priority_and_og_image() {
        let mut site = load_sample_site();
        site.site.base_url = Some("https://mishita.pages.dev/".to_string());

        let html = render_index(&site);
        assert!(html.contains(r#"fetchpriority="high""#));
        assert!(
            html.contains(r#"content="https://mishita.pages.dev/assets/photos/hero-mishita.svg""#)
        );
        assert!(html.contains("polaroid-monochrome"));
        assert!(html.contains(r#"id="visit-stats""#));
        assert!(html.contains(r#"id="visitor-count""#));
        assert!(html.contains(r#"id="pageview-count""#));
    }

    #[test]
    fn render_supports_public_indexing_and_color_portrait() {
        let mut site = load_sample_site();
        site.privacy.noindex = false;
        site.baby.portrait_monochrome = false;

        let html = render_index(&site);
        assert!(!html.contains(r#"name="robots" content="noindex, nofollow""#));
        assert!(!html.contains(r#"class="polaroid-monochrome""#));
    }
}
