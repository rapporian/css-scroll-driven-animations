# Scroll-Driven Animation Issues on iOS (Dioxus)

Minimal reproduction demonstrating two scroll-driven animation issues on iOS.

https://github.com/user-attachments/assets/css-scroll-driven-animations.mp4

## The Problem

Neither approach for scroll-driven animations works correctly on iOS:

| Mode | Web | iOS |
|------|-----|-----|
| **Pure CSS** (`scroll-timeline`) | Works | Not working |
| **Rust Animated** (`onscroll` handler) | Works | Freezes during scroll (Tao bug) |

### Pure CSS Mode

Uses CSS `scroll-timeline` to animate a progress bar and square based on scroll position. This is the modern, declarative approach but relies on browser support that isn't available in iOS WKWebView.

### Rust Animated Mode

Computes animation values in Rust via an `onscroll` handler. This should work as a fallback, but on iOS the Rust code freezes while scrolling is in progress due to a Tao bug. Animations only update after the scroll gesture ends, resulting in choppy, non-real-time animation.

## Expected Behavior

The progress bar and animated square should smoothly track scroll position in real-time as the user scrolls.

## Actual Behavior on iOS

- **Pure CSS**: No animation (scroll-timeline not supported)
- **Rust Animated**: Animation jumps to final position only after scroll ends

## Running the Demo

```bash
# Web (works correctly)
dx serve --platform web

# iOS (demonstrates the issues)
dx serve --platform ios
```

Click the toggle at the top of the screen to switch between Pure CSS and Rust Animated modes.

## Environment

- Dioxus 0.7.2
- Web
- iOS