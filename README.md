# CSS Scroll-Driven Animations Not Working on iOS (Dioxus)

CSS scroll-driven animations using `scroll-timeline` don't work on iOS. No workarounds due to the Rust scroll freeze bug.

https://github.com/user-attachments/assets/dcffbc67-471c-480a-b4ca-4cbf786a1338

## The Problem

| Mode | Web | iOS |
|------|-----|-----|
| **Pure CSS** (`scroll-timeline`) | Works | Not working |
| **Rust Animated** (`onscroll` handler) | Works | Freezes during scroll |

## Reproduction

```bash
git clone https://github.com/rapporian/css-scroll-driven-animations
cd css-scroll-driven-animations
dx serve --platform ios
```

The demo uses CSS like:

```css
.snap-container {
    scroll-timeline-name: --snap-scroll;
    scroll-timeline-axis: y;
}

.progress-bar-css {
    animation: progressGrow linear;
    animation-timeline: --snap-scroll;
}

@keyframes progressGrow {
    from { transform: scaleX(0); }
    to { transform: scaleX(1); }
}
```

## Expected Behavior

The progress bar and animated square should smoothly track scroll position using pure CSS, just as they do on web.

## Actual Behavior

On iOS, the CSS scroll-driven animations don't run at all. The elements remain static.

## Environment

- Dioxus 0.7.2
- Platform: iOS (WKWebView)
- Works correctly on: Web (Chrome, Safari, Firefox)
