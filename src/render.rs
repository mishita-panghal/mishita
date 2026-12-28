use std::collections::BTreeSet;

use maud::{DOCTYPE, Html, html};

use crate::model::SiteConfig;

/// Renders the main keepsake page (`index.html`).
pub fn render_index(site: &SiteConfig) -> String {
    let categories: BTreeSet<&str> = site.gallery.iter().map(|g| g.category.as_str()).collect();

    let markup = html! {
        (DOCTYPE)
        html lang="en" {
            (render_head(&site.site.title, site))
            body {
                a href="#main-content" class="skip-link visually-hidden" { "Skip to content" }

                header class="site-header" {
                    div class="container header-inner" {
                        a href="#top" class="brand" {
                            (decorative_sparkle_svg())
                            span class="brand-name" { (site.baby.nickname) }
                            span class="brand-tag" { (site.baby.birthday_badge) }
                        }
                        nav aria-label="Primary" class="site-nav" {
                            ul role="list" class="nav-list" {
                                li { a href="#story" { "Story" } }
                                li { a href="#milestones" { "12 Months" } }
                                li { a href="#gallery" { "Gallery" } }
                                li { a href="#wishes" { "Wishes" } }
                            }
                        }
                    }
                }

                main id="top" {
                    section class="hero" aria-labelledby="main-content" {
                        (decorative_bunting_svg())
                        div class="container hero-grid" {
                            div class="hero-copy" {
                                p class="eyebrow" {
                                    (site.baby.birthday_badge)
                                    " · "
                                    span id="age-counter" data-birth-date=(site.baby.birth_date_iso) {
                                        (site.baby.birth_date_display)
                                    }
                                }
                                h1 id="main-content" tabindex="-1" {
                                    (site.baby.full_name)
                                }
                                p class="hero-subtitle" { (site.site.subtitle) }
                                p class="hero-intro" { (site.baby.story_intro) }
                                div class="hero-actions" {
                                    button
                                        type="button"
                                        id="celebrate-btn"
                                        class="btn btn-primary"
                                    {
                                        "Celebrate Turning One"
                                    }
                                    a href="#milestones" class="btn btn-secondary" {
                                        "Explore 12 Months"
                                    }
                                }
                                p id="celebrate-status" class="celebrate-note" aria-live="polite" {}
                            }
                            figure class="hero-frame" {
                                img
                                    src=(format!("/{}", site.baby.hero_image))
                                    alt=(site.baby.hero_image_alt)
                                    width="640"
                                    height="640"
                                    fetchpriority="high";
                                figcaption {
                                    "One bright year of "
                                    (site.baby.nickname)
                                }
                            }
                        }
                    }

                    section id="story" class="section section-tinted" aria-labelledby="story-heading" {
                        div class="container" {
                            div class="section-header" {
                                h2 id="story-heading" { "Her First-Year Snapshot" }
                                p class="section-lead" {
                                    strong { (site.baby.nickname) ": " }
                                    (site.baby.name_meaning)
                                }
                            }

                            ul role="list" class="stats-grid" {
                                @for stat in &site.birth_stats {
                                    li class="stat-card" {
                                        span class="stat-label" { (stat.label) }
                                        strong class="stat-value" { (stat.value) }
                                        span class="stat-detail" { (stat.detail) }
                                    }
                                }
                            }

                            h3 class="subsection-heading" { "First-Year Favorites" }
                            ul role="list" class="favorites-grid" {
                                @for fav in &site.favorites {
                                    li class="favorite-card" {
                                        span class="pill" { (fav.category) }
                                        h4 class="card-title" { (fav.item) }
                                        p class="card-text" { (fav.note) }
                                    }
                                }
                            }
                        }
                    }

                    section id="milestones" class="section" aria-labelledby="milestones-heading" {
                        div class="container" {
                            div class="section-header" {
                                h2 id="milestones-heading" { "Month-by-Month Milestones" }
                                p class="section-lead" {
                                    "Twelve little chapters from sleepy newborn days to her first birthday steps."
                                }
                            }

                            div class="filter-bar" role="group" aria-label="Filter milestones by quarter" {
                                button type="button" class="filter-chip is-active" data-milestone-filter="all" aria-pressed="true" {
                                    "All 12 Months"
                                }
                                button type="button" class="filter-chip" data-milestone-filter="1" aria-pressed="false" {
                                    "Months 1–3"
                                }
                                button type="button" class="filter-chip" data-milestone-filter="2" aria-pressed="false" {
                                    "Months 4–6"
                                }
                                button type="button" class="filter-chip" data-milestone-filter="3" aria-pressed="false" {
                                    "Months 7–9"
                                }
                                button type="button" class="filter-chip" data-milestone-filter="4" aria-pressed="false" {
                                    "Months 10–12"
                                }
                            }

                            ol role="list" class="timeline-grid" id="milestone-list" {
                                @for milestone in &site.milestones {
                                    li class="milestone-card" data-quarter=(milestone.quarter) {
                                        div class="milestone-top" {
                                            span class="month-number" { (format!("M{:02}", milestone.month)) }
                                            span class="pill pill-warm" { (milestone.badge) }
                                        }
                                        h3 class="card-title" { (milestone.title) }
                                        p class="milestone-date" { (milestone.date_label) }
                                        p class="card-text" { (milestone.highlight) }
                                    }
                                }
                            }
                        }
                    }

                    section id="gallery" class="section section-tinted" aria-labelledby="gallery-heading" {
                        div class="container" {
                            div class="section-header" {
                                h2 id="gallery-heading" { "Keepsake Gallery" }
                                p class="section-lead" {
                                    "Illustrated keepsake placeholders are ready now—swap in real photos anytime in "
                                    code { "assets/photos/" }
                                    "."
                                }
                            }

                            div class="filter-bar" role="group" aria-label="Filter gallery by category" {
                                button type="button" class="filter-chip is-active" data-gallery-filter="all" aria-pressed="true" {
                                    "All Keepsakes"
                                }
                                @for cat in &categories {
                                    button type="button" class="filter-chip" data-gallery-filter=(cat) aria-pressed="false" {
                                        (cat)
                                    }
                                }
                            }

                            ul role="list" class="gallery-grid" id="gallery-list" {
                                @for (idx, item) in site.gallery.iter().enumerate() {
                                    li class="gallery-card" data-category=(item.category) {
                                        button
                                            type="button"
                                            class="gallery-trigger"
                                            data-lightbox-index=(idx)
                                            data-src=(format!("/{}", item.image))
                                            data-alt=(item.alt)
                                            data-title=(item.title)
                                            data-caption=(item.caption)
                                            data-date=(item.date_label)
                                        {
                                            img
                                                src=(format!("/{}", item.image))
                                                alt=(item.alt)
                                                width="480"
                                                height="360"
                                                loading="lazy";
                                            div class="gallery-meta" {
                                                span class="pill" { (item.category) }
                                                strong class="gallery-title" { (item.title) }
                                                span class="gallery-date" { (item.date_label) }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    section id="wishes" class="section" aria-labelledby="wishes-heading" {
                        div class="container" {
                            div class="section-header" {
                                h2 id="wishes-heading" { "Family Wishes & Blessings" }
                                p class="section-lead" {
                                    "Notes of love gathered for Mishita's very first birthday."
                                }
                            }
                            ul role="list" class="wishes-grid" {
                                @for wish in &site.wishes {
                                    li class="wish-card" {
                                        blockquote class="wish-quote" {
                                            p { (wish.message) }
                                        }
                                        p class="wish-author" {
                                            strong { (wish.author) }
                                            " · "
                                            span { (wish.relation) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                footer class="site-footer" {
                    div class="container footer-inner" {
                        p { (site.site.footer_note) }
                        p class="footer-sub" {
                            "Built with Rust + Maud · Hosted on Cloudflare Workers Static Assets"
                        }
                    }
                }

                dialog
                    id="gallery-lightbox"
                    class="lightbox"
                    closedby="any"
                    aria-labelledby="lightbox-title"
                {
                    div class="lightbox-surface" {
                        div class="lightbox-header" {
                            div {
                                p id="lightbox-date" class="lightbox-date" {}
                                h1 id="lightbox-title" class="lightbox-title" { "Keepsake Preview" }
                            }
                            form method="dialog" {
                                button type="submit" class="btn btn-close" autofocus {
                                    "Close"
                                }
                            }
                        }
                        figure class="lightbox-figure" {
                            img id="lightbox-image" src="" alt="" width="640" height="480";
                            figcaption id="lightbox-caption" class="lightbox-caption" {}
                        }
                        div class="lightbox-controls" {
                            button type="button" id="lightbox-prev" class="btn btn-secondary" {
                                "Previous"
                            }
                            button type="button" id="lightbox-next" class="btn btn-secondary" {
                                "Next"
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

/// Renders a friendly `404.html` page for Cloudflare Workers Static Assets (`404-page` mode).
pub fn render_not_found(site: &SiteConfig) -> String {
    let page_title = format!("Page Not Found | {}", site.baby.nickname);
    let markup = html! {
        (DOCTYPE)
        html lang="en" {
            (render_head(&page_title, site))
            body class="not-found-body" {
                main class="not-found-card" {
                    (decorative_sparkle_svg())
                    h1 { "Oops—this keepsake page wandered off!" }
                    p {
                        "We couldn't find that memory page, but "
                        (site.baby.nickname)
                        "'s 1st birthday storybook is right back home."
                    }
                    a href="/" class="btn btn-primary" { "Back to Birthday Home" }
                }
            }
        }
    };
    markup.into_string()
}

fn render_head(title: &str, site: &SiteConfig) -> Html {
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
            meta name="theme-color" content="#fff9f4";
            link rel="icon" type="image/svg+xml" href=(format!("/{}", site.baby.hero_image));
            link rel="stylesheet" href="/assets/styles.css";
        }
    }
}

fn decorative_sparkle_svg() -> Html {
    html! {
        svg class="icon-sparkle" aria-hidden="true" viewBox="0 0 24 24" width="24" height="24" {
            path fill="currentColor" d="M12 2l2.1 6.2L20.5 10l-6.4 1.8L12 18l-2.1-6.2L3.5 10l6.4-1.8z" {}
        }
    }
}

fn decorative_bunting_svg() -> Html {
    html! {
        svg class="hero-bunting" aria-hidden="true" viewBox="0 0 1200 72" preserveAspectRatio="none" {
            path d="M0 12 Q300 46 600 18 T1200 14" fill="none" stroke="#e4b7a0" stroke-width="2.5" {}
            polygon points="90,22 128,27 105,60" fill="#f3b6b0" {}
            polygon points="210,31 248,34 226,66" fill="#f6cf78" {}
            polygon points="330,32 368,29 349,62" fill="#b7d7c5" {}
            polygon points="460,24 498,20 480,54" fill="#f3b6b0" {}
            polygon points="620,18 658,15 640,49" fill="#f6cf78" {}
            polygon points="760,12 798,10 780,44" fill="#b7d7c5" {}
            polygon points="900,10 938,11 919,45" fill="#f3b6b0" {}
            polygon points="1040,12 1078,14 1058,47" fill="#f6cf78" {}
        }
    }
}
