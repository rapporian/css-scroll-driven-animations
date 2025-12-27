//! Minimal reproduction demonstrating scroll-driven animation issues on iOS:
//!
//! 1. **Pure CSS mode**: Uses CSS `scroll-timeline` for animations.
//!    Works on web browsers, but not supported on Dioxus iOS.
//!
//! 2. **Rust Animated mode**: Computes animations via `onscroll` handler.
//!    On iOS, Rust code freezes during scroll due to a Tao bug, causing
//!    animations to only update after scrolling stops (no real-time scrubbing).

use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

// =============================================================================
// Constants
// =============================================================================

const SECTIONS: [(&str, &str, &str); 5] = [
    ("#1a1a2e", "Welcome", "Scroll to begin"),
    ("#16213e", "Features", "Watch the square animate"),
    ("#0f3460", "Pricing", "Snapping + scrubbing combined"),
    ("#1a1a2e", "About", "Pure Rust, cross-platform"),
    ("#16213e", "Contact", "Scroll back up to reverse"),
];

// =============================================================================
// Components
// =============================================================================

#[component]
fn App() -> Element {
    let mut use_pure_css = use_signal(|| true);
    let pure_css = use_pure_css();

    rsx! {
        style { {CSS} }
        MethodIndicator { pure_css, on_toggle: move |_| use_pure_css.toggle() }
        if pure_css {
            PureCssDemo {}
        } else {
            RustAnimatedDemo {}
        }
    }
}

#[component]
fn MethodIndicator(pure_css: bool, on_toggle: EventHandler<()>) -> Element {
    let label = if pure_css { "Pure CSS" } else { "Rust Animated" };

    rsx! {
        div { class: "method-indicator", onclick: move |_| on_toggle.call(()),
            "Method: "
            span { class: "method-value", "{label}" }
            span { class: "method-hint", " (click to switch)" }
        }
    }
}

#[component]
fn PureCssDemo() -> Element {
    rsx! {
        div { class: "snap-container",
            div { class: "animated-square animated-square-css" }
            div { class: "progress-bar progress-bar-css" }
            Sections {}
        }
    }
}

#[component]
fn RustAnimatedDemo() -> Element {
    let mut scroll_progress = use_signal(|| 0.0_f64);
    let progress = scroll_progress();

    let x_percent = progress * 90.0;
    let rotation = progress * 1440.0;
    let scale = 1.0 + (progress * std::f64::consts::PI * 4.0).sin() * 0.3;
    let border_radius = 8.0 + (progress * std::f64::consts::PI * 4.0).cos().abs() * 42.0;

    let on_scroll = move |evt: Event<ScrollData>| {
        let data = evt.data();
        let max_scroll = data.scroll_height() - data.client_height();
        if max_scroll > 0 {
            let new_progress = (data.scroll_top() / max_scroll as f64).clamp(0.0, 1.0);
            scroll_progress.set(new_progress);
        }
    };

    rsx! {
        div { class: "snap-container", onscroll: on_scroll,
            div {
                class: "animated-square",
                style: "transform: translateY(-50%) translateX(calc({x_percent}vw - 50px)) rotate({rotation:.1}deg) scale({scale:.2}); border-radius: {border_radius:.1}px;",
            }
            div { class: "progress-bar", style: "transform: scaleX({progress:.3});" }
            Sections {}
        }
    }
}

#[component]
fn Sections() -> Element {
    rsx! {
        for (i, (color, title, subtitle)) in SECTIONS.iter().enumerate() {
            section { class: "snap-section", style: "background: {color};",
                div { class: "content",
                    span { class: "section-number", "0{i + 1}" }
                    h1 { "{title}" }
                    p { "{subtitle}" }
                }
                nav { class: "dots",
                    for j in 0..SECTIONS.len() {
                        span { class: if i == j { "dot active" } else { "dot" } }
                    }
                }
            }
        }
    }
}

// =============================================================================
// Styles
// =============================================================================

const CSS: &str = r#"
* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

/* Method Indicator */
.method-indicator {
    position: fixed;
    top: 1rem;
    left: 50%;
    transform: translateX(-50%);
    background: rgba(0, 0, 0, 0.7);
    padding: 0.5rem 1rem;
    border-radius: 8px;
    font-family: monospace;
    font-size: 0.9rem;
    color: #888;
    z-index: 200;
    white-space: nowrap;
    cursor: pointer;
    transition: background 0.2s ease;
}

.method-indicator:hover {
    background: rgba(0, 0, 0, 0.9);
}

.method-value {
    color: #667eea;
    font-weight: bold;
}

.method-hint {
    color: #555;
    font-size: 0.75rem;
}

/* Snap Container */
.snap-container {
    height: 100vh;
    overflow-y: scroll;
    -webkit-overflow-scrolling: touch;
    scroll-snap-type: y mandatory;
    scroll-timeline-name: --snap-scroll;
    scroll-timeline-axis: y;
    scrollbar-width: thin;
    scrollbar-color: #1a1a2e #1a1a2e;
}

.snap-container::-webkit-scrollbar {
    width: 8px;
}

.snap-container::-webkit-scrollbar-track,
.snap-container::-webkit-scrollbar-thumb {
    background: #1a1a2e;
}

/* Sections */
.snap-section {
    height: 100vh;
    display: flex;
    justify-content: center;
    align-items: center;
    position: relative;
    scroll-snap-align: start;
    scroll-snap-stop: always;
}

.content {
    text-align: center;
    color: white;
}

.section-number {
    font-size: 6rem;
    font-weight: 100;
    opacity: 0.2;
    display: block;
    line-height: 1;
}

h1 {
    font-size: 3rem;
    font-weight: 700;
    margin: -1.5rem 0 0.75rem;
}

p {
    font-size: 1.1rem;
    opacity: 0.7;
}

/* Navigation Dots */
.dots {
    position: absolute;
    right: 2rem;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
}

.dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.3);
    transition: all 0.2s ease;
}

.dot.active {
    background: white;
    transform: scale(1.4);
}

/* Animated Square */
.animated-square {
    position: fixed;
    top: 50%;
    left: 20px;
    width: 60px;
    height: 60px;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    box-shadow: 0 0 30px rgba(102, 126, 234, 0.6);
    z-index: 100;
    will-change: transform;
}

.animated-square-css {
    animation: squareMove linear;
    animation-timeline: --snap-scroll;
}

@keyframes squareMove {
    0% {
        transform: translateY(-50%) translateX(0) rotate(0deg) scale(1);
        border-radius: 8px;
    }
    25% {
        transform: translateY(-50%) translateX(calc(22.5vw - 12.5px)) rotate(360deg) scale(1.3);
        border-radius: 50px;
    }
    50% {
        transform: translateY(-50%) translateX(calc(45vw - 25px)) rotate(720deg) scale(0.7);
        border-radius: 8px;
    }
    75% {
        transform: translateY(-50%) translateX(calc(67.5vw - 37.5px)) rotate(1080deg) scale(1.3);
        border-radius: 50px;
    }
    100% {
        transform: translateY(-50%) translateX(calc(90vw - 50px)) rotate(1440deg) scale(1);
        border-radius: 8px;
    }
}

/* Progress Bar */
.progress-bar {
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
    height: 3px;
    background: linear-gradient(90deg, #667eea, #764ba2, #f093fb);
    transform-origin: left;
    z-index: 100;
}

.progress-bar-css {
    animation: progressGrow linear;
    animation-timeline: --snap-scroll;
}

@keyframes progressGrow {
    0% { transform: scaleX(0); }
    100% { transform: scaleX(1); }
}
"#;
