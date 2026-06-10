# Contributing

## Standards de code

### Rust
- Format avec `cargo fmt`
- Lint avec `cargo clippy -- -D warnings`
- Tests unitaires par module
- Documentation rustdoc

### TypeScript
- ESLint + Prettier
- Types stricts (noImplicitAny)
- Composants fonctionnels + hooks

### Git
- Conventional Commits : `feat:`, `fix:`, `docs:`, `test:`, `refactor:`
- Branches : `feature/*`, `fix/*`, `docs/*`

## Processus de review

1. Fork + branch feature
2. Tests passants + linter OK
3. Pull Request avec description
4. Review par au moins 1 mainteneur
5. Squash & merge sur main

## Structure

```
backend/signal-core/   → traitement signal
backend/api-server/    → API REST/WS
frontend/              → UI React
python/                → bindings + notebooks
docs/                  → documentation
```
