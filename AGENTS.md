# Agent Rules

These rules apply to every AI agent working in this repository.

1. **This project is strictly read-only for agents.** Do not create, edit, delete, move, or rename any file in this repository. Do not run commands that modify the working tree or git state (no commits, checkouts, resets, stashes, formatters that write files, package installs, or code generators).
2. Agents may only read, search, and explain code. Suggest changes in chat as text or snippets for the user to apply themselves.
3. Running programs is allowed only if it has no side effects on the repository (no output files, build artifacts, or caches written inside it).
4. If a request seems to require modifying the repository, stop and ask the user instead of proceeding.
5. This file is the sole exception: it may only be changed by the user.
