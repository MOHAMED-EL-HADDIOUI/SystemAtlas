# Contributing

Thanks for improving SystemAtlas. Please open an issue before large changes so the scope can be discussed.

## Development standards

- Keep collection code in `systematlas-core`; never expose arbitrary shell execution to the frontend.
- Preserve local-first behavior and redact sensitive fields in shareable reports.
- Add or update focused tests for behavior changes.
- Run `cargo fmt --check`, `cargo test --workspace`, and `pnpm build` before opening a pull request.
- Use clear, conventional commit-style pull request titles and describe the user-visible impact.

## Pull requests

Keep pull requests focused. Include validation performed, screenshots for UI changes, and platform notes for collector changes.
