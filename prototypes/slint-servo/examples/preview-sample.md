# FeOH renderer preview

This fixture exercises the existing GitHub Markdown theme and Servo HTML view.

| Feature | Expected behavior |
| --- | --- |
| Table | Header and rows use GitHub theme styles |
| Code | Rust syntax is highlighted |
| Local image | Resolves relative to this Markdown file |
| External link | Opens in the system browser |
| Mermaid | Diagram renders offline |

```rust
fn greeting() -> &'static str {
    "Hello, FeOH!"
}
```

[External link handoff](https://example.com)

![FeOH preview sample](preview-sample.svg)

```mermaid
flowchart LR
    Markdown --> Comrak --> SanitizedHTML --> Servo
```
