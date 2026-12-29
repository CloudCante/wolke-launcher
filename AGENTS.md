# Wolke development rules

Wolke is a Rust-first Android launcher, initially for the owner's Galaxy S25 Ultra.

- Keep implementations small; do not add abstractions or dependencies for hypothetical requirements.
- Reuse Android APIs and mature libraries rather than reimplement infrastructure.
- Keep Java/Kotlin limited to Android integration as far as practical.
- Explain new dependencies and major architecture decisions before introducing them.
- Start with one Rust library; split crates only when needed.
- No backend, database, telemetry, root requirement or unnecessary permissions.
- Do not remove, disable or replace the system launcher during early prototype tests.
- Keep signing keys, secrets and machine-local configuration out of Git.
- Do not commit or push unless explicitly requested.
- Verify a change with the smallest relevant build or test before calling it complete.
