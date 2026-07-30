# Product

## Register

product

## Users

Solo developer (the project owner), testing TextSwitch's AI `@commands` (grammar fix, tone rewrite, summarize, etc.) and grammar highlighting in a browser before wiring behavior into the Rust desktop app. Used locally, short focused sessions, fast iteration on prompts and command output.

## Product Purpose

A lightweight web Studio playground that mirrors the Rust app's inline AI command behavior (`@fix`, `@improve`, `@polite`, ...) so the owner can test prompt behavior and grammar highlighting without rebuilding/running the native app. Success = fast to scan output, obvious when a request is in flight, no friction testing one command after another.

## Brand Personality

Calm, minimal, editorial. Quiet and typographic, generous whitespace, restrained color, no forced "AI product" theatrics. Precision over decoration, but not as dense/keyboard-heavy as a power-user dev tool.

## Anti-references

Not generic SaaS: no purple/blue gradient hero, no bootstrap-style card grids, no hero-metric stat blocks, no glassmorphism, no gradient text. Not a marketing page, this is a working tool, so no persuasive copy or CTAs.

## Design Principles

- Content first: the text and its transformed output are the interface, chrome stays out of the way.
- One clear state at a time: idle, typing, loading, result. Never ambiguous whether something is running.
- Restrained color: tinted neutrals plus a single accent used only for the active/result state.
- Editorial typography: real hierarchy through scale and weight, not boxes and borders.

## Accessibility & Inclusion

Standard WCAG AA contrast. Full keyboard operability (tab to command input, run on Enter). Respect `prefers-reduced-motion` for the loading indicator.
