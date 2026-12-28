# `wproj` Project Tool Usage

## Scope

This document explains the main project-level workflows handled by `wproj`.

## Show Help

```bash
wproj --help
```

## Initialize A Project

```bash
wproj init --work-root .
```

Bootstrap from a remote repo:

```bash
wproj init \
  --work-root /srv/wp/demo \
  --repo https://github.com/example/project-conf.git
```

Bootstrap missing managed directories from a seed directory (common in containers):

```bash
wpadm init --work-root /data --seed /seed
```

`--seed` copies a managed directory (`conf` / `models` / `topology` / `connectors`) only when the target is missing. An existing target (even an empty directory) is never touched: no files are filled in and nothing is overwritten. `wparse.local.toml` follows the same missing-only rule. `--seed` can be combined with `--repo`: the seed initializes the local skeleton first, then the remote sync replaces managed directories wholesale.

`wparse daemon` also accepts `--seed` and runs the same idempotent bootstrap before starting:

```bash
wparse daemon --work-root /data --seed /seed
```

## Check A Project

```bash
wproj check --work-root .
wproj check --work-root . --what wpl --fail-fast
```

## Data Operations

```bash
wproj data check --work-root .
wproj data clean --work-root .
wproj data stat --work-root .
wproj data validate --work-root .
```

## Topology Inspection

```bash
wproj model sources --work-root .
wproj model sinks --work-root .
wproj model route --work-root .
```

## Runtime Operations

```bash
wproj engine status --work-root .
wproj engine reload --work-root . --reason "manual reload"
```

For the detailed runtime workflow, see [../operations/admin.md](../operations/admin.md).

## Remote Project Sync

```bash
wproj conf update --work-root .
wproj conf update --work-root . --version 1.4.3
```

Dual-repo mode:

```bash
wproj conf update --work-root . --group models --version 1.4.3
wproj conf update --work-root . --group infra --version 1.1.0
```

Dual-repo config (`conf/wparse.toml`):

```toml
[project_remote]
enabled = true
repo = ""

[project_remote.models]
repo = "https://github.com/wp-labs/wp-rule.git"
init_version = "0.1.0"

[project_remote.infra]
repo = "https://github.com/wp-labs/editor-monitor-conf.git"
init_version = "0.1.6"
```

> For architecture overview, version resolution rules, sync flow, and state file format, see [../operations/project-sync.md](../operations/project-sync.md).

## Rescue Statistics

```bash
wproj rescue stat --work-root .
wproj rescue stat --work-root . --detail
```

## Self Update

```bash
wproj self check
wproj self update --yes
```

## Related Docs

- CLI usage guide: [index.md](index.md)
- Runtime admin usage: [../operations/admin.md](../operations/admin.md)
- Remote project sync and reload SOP: [../operations/project-sync.md](../operations/project-sync.md)
