# Changelog

English | [中文](./CHANGELOG.md)

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [0.44.1-alpha] - 2026-12-31

### Fixed
- **VictoriaMetrics metric labels with hyphens no longer drop records** (upgraded to wp-connectors v0.28.1): fields such as `wist-gw_id` from `WP_GLOBAL_TAGS` become metric labels, but Prometheus label names only allow `[a-zA-Z_][a-zA-Z0-9_]*`; this previously failed with `'wist-gw_id' is not a valid label name` and dropped records under `drop_when_error`. Label names are now normalized by Prometheus rules (`-` / `.` / `:` etc. become `_`, a leading digit gets a `_` prefix), so `wist-gw_id` is emitted as `wist_gw_id`; `keep_labels` / `drop_labels` still match the original field names, and normalized collisions or the reserved `__` prefix return a clear error.

## [0.44.0-alpha] - 2026-12-28

### Changed
- **VictoriaMetrics output is now generic metric export (upgraded to wp-connectors v0.28.0)**: each input record produces one sample from `__name__` / `values` (field paths configurable via `name_field` / `value_field`), metric type and HELP are declared via optional `[[metrics]]`, and undeclared metrics are written as gauge; `time_field` selects the event-time field (non-zero Unix milliseconds). This matches the `__name__` / `values` / `ts` / `instance` metric records emitted to monitor outputs since 0.43.1, so self-monitoring can be written to VM directly.
- **Breaking**: removed the hardcoded `stage`-based WParse/WFusion dispatch, local CPU/memory sampling, and parameters `mapping` / `match_fields` / `match_name` / `output_name` / `label_aliases` / `time_format` / `time_zone` / `time_unit` / `compat`; filtering, renaming, and sample splitting move to upstream OML. Legacy `insert_url` / `flush_interval_secs` are mapped to `endpoint` + `api_path` / `flush_secs` with a warning (explicit new keys win); configuration errors only log a warning and disable the sink instead of blocking startup.
- The default connector template (`docker/default_setting`) now uses the new `endpoint` / `api_path` / `flush_secs` keys for the VictoriaMetrics sink.

## [0.43.2-alpha] - 2026-12-27

### Changed
- **Breaking**: **Self-monitoring metrics are now process-cumulative** (upgraded to wp-motor v1.49.4): `values` emitted to monitor outputs is the cumulative count since process start instead of the window delta. Series seen before keep emitting their last cumulative value and full labels during idle windows, updating only `ts`; the tail window on shutdown is merged before sending. Downstream consumers expecting per-window deltas must diff cumulative values or use `rate` / `increase`. VictoriaMetrics defaults to gauge (latest value overwrites); keeping `type = "counter"` will double-accumulate these cumulative values.
- Statistics counters accumulate as `u64`; when exported to `values` / `DataField`, values past `i64::MAX` wrap to 0 instead of becoming negative.

## [0.43.1-alpha] - 2026-12-24

### Changed
- **Monitor metrics with wp-motor v1.49.3**: monitor window deltas are now emitted as metric records (`__name__` / `values` / `ts` / `instance`) to all monitor outputs, with the pending tail window flushed on shutdown. Statistic dimension fields are renamed to `source_type`, `package_name`, `rule_name`, `sink_group`, and `sink_name` (keeping `wp_access_ip` and adding `source_name`). Sink-group `@recv` targets remain in the terminal table but are no longer exported as `wparse_send_to_sink`; idle picker windows no longer emit zero-value pick rows.

## [0.43.0-alpha] - 2026-12-22

### Added
- **Container seed bootstrap via `wpadm init --seed` / `wparse daemon --seed`**:
  `wpadm init --work-root /data --seed /seed` populates a managed directory
  (`conf` / `models` / `topology` / `connectors`) or `wparse.local.toml` only when the
  target is missing. Existing targets (even empty directories) are never touched — no
  files are filled in or overwritten; a deleted directory is restored from the seed on
  the next start. `--seed` combines with `--repo` (seed fills missing skeleton first,
  then remote sync replaces managed directories wholesale), and `wparse daemon` can
  take `--seed` directly to run the same idempotent bootstrap before startup. Container
  entrypoints no longer need the shell copy loop; without `--seed`, initialization keeps
  its previous behavior.

## [0.42.2-alpha] - 2026-12-12

### Fixed
- **Admin reload failures now carry the underlying error**: the 500 body and the daemon log
  append the error source chain, so a full disk (`No space left on device`), a read-only mount,
  or a permission problem no longer collapses into `set origin URL failed` / `reload failed`.
  The response shape (`request_id` / `result` / `accepted`) is unchanged.
- Engine upgraded to wp-motor v1.49.2: runtime rule reloads keep the source in
  `ReloadFailed.reason` as well.

## [0.42.1-alpha] - 2026-12-12

### Fixed
- **Log timestamps keep their original offset** (upgraded to wp-motor v1.49.0 / wp-lang v0.10.1 /
  wp-model-core v0.10.3): times parsed by `time` / `time/clf` carry `+0800`, `Z`, and so on, and
  `Time::to_ts*` converts with that offset. The same wall clock written as `+0800` and `+0000` now
  yields timestamps 8 hours apart; the `zone` argument only applies to values without an offset.
  nginx access logs no longer need to fall back to the envelope `ts` for `occur_time`.

### Changed
- Engine upgraded to wp-motor v1.49.0: adds `wp-sink-filter`, and sink filter files support
  whole-line comments.

## [0.42.0-alpha] - 2026-12-07

### Added
- **Metric dynamic-label passthrough** (upgraded to wp-motor v1.47.0 / wp-lang v0.10.0):
  WPL can capture the whole `metric` object with `json(obj@metric, ...)`, and OML can
  pass every label through with `object { * = read(metric); tenant_id = read(...) ; }`
  while still injecting tenant/selection labels.
- **OML object spread member `*`**: a missing source writes nothing and non-object
  sources are not spread; nested `object` / `array` literals are supported too.

## [0.41.0-alpha] - 2026-12-02

### Added
- **UDP output (`type = "udp"`)** (upgraded to wp-motor v1.46.0): every message is sent as its own UDP
  datagram, which makes it easy to feed results to a UDP collector. Configure `addr` (IPv4, IPv6 or
  hostname), `port` (default 514), `fmt` (default `raw`; also `json` / `csv` / `show` / `kv` /
  `proto-text`) and `send_buffer_size`. New projects get a `udp_sink` connector template automatically.
  No framing, no TLS and no reconnect (UDP has no connection semantics).
- Upgraded `wp-connectors` v0.26.0 -> v0.27.0: its udp sink (moved to `wp-core-connectors`) is removed
  so the same sink kind is not registered twice.

## [0.40.1-alpha] - 2026-12-02

### Fixed
- **Only one sink_group received data when items were split across groups** (upgraded to wp-motor v1.45.1):
  when different `[[item]]` outputs of one OML set were subscribed by different `sink_group`s
  (e.g. `oml = ["set.a"]` and `oml = ["set.b"]`), only one group used to get any records. Every group
  now receives the input and runs only the items it subscribes to, without delivering the same input twice.
- **No duplicate delivery to replicas when `parallel > 1`**: replicas of one group still take turns
  batch by batch while a rule is bound to several groups.
- **Equal-length `oml` matcher ties are reported**: when two groups match the same item with different
  matchers of the same length, `wpadm project check --what oml` reports `OmlBindingConflict` instead of
  silently picking one by load order.

### Changed
- The conflict check is relaxed from "a set belongs to exactly one group" to "an item belongs to exactly
  one group"; different items of a set may go to different groups.

## [0.40.0-alpha] - 2026-12-02

### Added
- **One OML subscription can now produce multiple outputs** (upgraded to wp-motor v1.45.0): a single `.oml` file can declare
  several output models under one `name` (subscription) using `[[key]]`, so data parsed by one WPL rule can be transformed
  into multiple results without subscribing the same rule again. A header-level `static { ... }` block is shared by every
  output in that subscription.
- **`sink_group.oml` matchers can target a whole set or one output**: a set name (e.g. `web_outputs`) routes every output
  in the set to the group, while `web_outputs.x` targets exactly one output. The qualified name is also exposed in the
  output's model metadata for downstream routing and metrics.
- **`wpadm project check --what oml` validates multi-output structure**: set name collisions and the same rule being
  subscribed by several sets are reported as errors instead of silently picking one winner.

### Changed
- **Existing models need no changes**: `.oml` files without `[[...]]` behave exactly as before (a single implicit output
  whose qualified name equals `name`), so old projects keep working. Set names and `[[key]]` values must not contain `.`;
  the dot is reserved for the `set.output` qualifier.

## [0.39.0-alpha] - 2026-11-29

### Added
- **OML privacy metrics** (wp-motor v1.44.0 / wp-connectors v0.26.0): per-model, per-operator, per-kind and per-outcome
  counters for `mask` / `mask_text` / `hash` / `tokenize`, exported as `oml_privacy_handled_total` /
  `oml_privacy_fragments_total`, plus a startup summary of declared privacy operators.
- **`wpadm project check --what oml` PII warnings**: non-blocking hints when a field looks like PII (phone, ID card,
  email, credential, IP, address, name) but has no privacy operator attached.

### Fixed
- **`mask_text(domain)` no longer stacks redaction prefixes** when re-scanning an already-redacted value.
- **`mask_text(http_auth)` / `mask_text(pii)` no longer double-count** fragments when the output is unchanged.
- **VictoriaMetrics timestamps take effect** (wp-connectors v0.26.0) after fixing the query parameter name.

## [0.38.2-alpha] - 2026-11-26

### Added
- **New `max_connection_age_secs` for TCP/TLS sinks** (upgraded to wp-motor v1.43.0 / wp-core-connectors 0.12.0): once a connection is older than this many seconds, the sink reconnects before the next write; the reconnect re-reads `tls.cert` / `tls.key` / `tls.ca`, so rotated client certificates take effect without a process restart. TLS sinks default to 24 hours, plaintext TCP stays off, and an explicit `0` disables it; per-sink override is supported. Reconnects carry a jitter to avoid a thundering herd, and the pre-reconnect graceful shutdown is bounded to 2s.

## [0.38.1-alpha] - 2026-11-26

### Fixed
- **macOS release binaries no longer depend on Homebrew OpenSSL**: OpenSSL is now vendored and statically linked, fixing `dyld: Library not loaded: libssl.4.dylib` on machines without `/opt/homebrew/opt/openssl@4`. The official macOS binaries now only depend on macOS system libraries.

## [0.38.0-alpha] - 2026-11-26

### Added
- **New `mask_text(kind)` OML operator for text scanning** (upgraded to wp-motor v1.42.0): masks only the recognized sensitive fragments inside mixed text such as log lines and HTTP payloads, leaving everything else untouched. Supports `mask_text(pii)`, `mask_text(mobile)`, `mask_text(id_card)`, `mask_text(mail)`, `mask_text(ip)`, `mask_text(domain)` and `mask_text(http_auth)`. `mask(kind)` keeps its whole-value / fail-closed semantics.

### Changed
- Upgraded `wp-connectors` to v0.25.0 (Kafka Source SASL_SSL support).

## [0.37.1-alpha] - 2026-11-25

### Added
- **New `hex_decode` OML pipe** (upgraded to wp-motor v1.41.0): decodes a hex string back to UTF-8 text, written as `pipe take(raw) | hex_decode` with no arguments. Suits vendor logs that ship a payload as hex inside a JSON field. Invalid hex, or bytes that are not valid UTF-8, keep the original value instead of aborting the parse.

## [0.37.0-alpha] - 2026-11-20

### Added
- **`wparse check`, an offline config check** (upgraded to wp-motor v1.40.0): loads the project through the same path as the daemon, starts no sinks/sources, takes no locks and writes no files; suitable for pre-deploy gating and CI.
  - Exit codes: `0` no issues, `1` semantic errors, `2` config load failure.
  - Checks: duplicate `sink_group` names, the same `oml`/`rule` matcher bound by multiple groups, rule/model index divergence (runtime silently falls back to passthrough), and inert bindings that match no model/rule.
  - `--json` emits a machine-readable report; `--strict` also fails on warnings.
- **Site-local startup fail-closed**: set `[validate] deny_duplicate_oml = true` in `wparse.local.toml` and a duplicate `oml` binding makes the engine fail to start. The file is not replaced by `project_remote`, so it works as a site policy.
- **Startup duplicate-binding warnings**: the daemon now logs an `ERROR` with the group names and source files when route loading finds duplicate matchers or duplicate group names.

### Changed
- `wparse check` also validates `wparse.local.toml`; a malformed site overlay now exits with code `2` instead of being ignored.

## [0.36.4-alpha] - 2026-11-15

### Added
- **Three relay switches** (upgraded to wp-motor v1.39.4): "keep the upstream meta" is now configurable instead of fixed, and every default equals the behaviour before the switches existed:

  | Switch | Default | Scope | When `false` |
  | --- | --- | --- | --- |
  | `UPSTREAM_EVENT_ID_KEEP` | `true` | `wp_event_id` | re-identify at this instance, overwriting the upstream value |
  | `UPSTREAM_SRC_KEEP` | `true` | `wp_src_key` / `wp_src_ip` | overwrite with this instance's source key / peer IP |
  | `UPSTREAM_EVENT_MD5_KEEP` | `true` | `wp_event_md5` (only when `gen_event_md5 = true`) | recompute from this instance's payload |

  Together with the existing `UPSTREAM_OML_NAME_KEEP` (default `false`) the four switches cover one semantic axis each; all are read from the process environment, so a `.env` works too.

### Changed
- **Meta writes now follow upsert semantics**: append when upstream is absent, leave untouched when kept, and **remove every same-named field before appending** when overridden, so a record never carries two identically named meta fields. Overriding `wp_event_id` updates the internal handle together with the field.
- `wp_event_md5` is no longer recomputed when the upstream digest is kept.

## [0.36.3-alpha] - 2026-11-15

### Fixed
- **Relay chains no longer overwrite upstream `wp_*` meta** (upgraded to wp-motor v1.39.3): when B's rule extracts the upstream `wp_event_id` / `wp_src_key` / `wp_src_ip` / `wp_event_md5` as ordinary fields, this instance neither overwrites nor duplicates them. `wp_event_id` is adopted only as **canonical decimal** (all digits, no leading zero, non-zero); on adoption the internal handle is synced so the field matches the `id=` in logs/routing. Otherwise the field is kept and a fresh internal id is issued with one WARN. Previously upstream `wp_src_key` / `wp_event_md5` were appended a second time.
- **`wp_oml_name` is no longer duplicated on relay** (upgraded to wp-connector-utils 0.5.2): the `tcp` / `syslog` / `kafka` / `file` sinks used to append `wp_oml_name` unconditionally; they now replace any same-named field with this instance's OML name, so exactly one survives.

### Added
- **`UPSTREAM_OML_NAME_KEEP`** environment variable (default `false`): set to `true` to keep the upstream (original stage) `wp_oml_name` instead of appending. Read from the process environment like `WP_INS_ID` / `WP_GLOBAL_TAGS`, so a `.env` works too; accepts `1/true/yes/on` and `0/false/no/off`.

### Note
- On relay, `wp_src_key` / `wp_src_ip` keep the **upstream** value (the original entry point). Record this instance's own ingress via `WP_GLOBAL_TAGS` (e.g. `stage=b`) or an explicit rule field.
- Docs: relay semantics and the new switch are covered in `09-metadata.md`, `08-variables_and_sec_key.md` and `operations/instance-id.md`.

## [0.36.2-alpha] - 2026-11-14

### ⚠️ BREAKING CHANGES
- **`wp_event_id` now uses a deterministic layout** (upgraded to wp-motor v1.39.2 / wp-lang 0.9.1 / wp-model-core 0.10.2): the value is `secs(32) | instance_id(10) | per-second counter(22)`. The previous scheme was a random 63-bit seed plus a process-local counter, so two machines starting in the same second emitted identical sequences (follow-up to wp-labs/warp-parse#374). Time now sits in the high bits, so numeric comparison is time order (valid until 2106-02-07). The field is still a string, so mixed old/new rows still insert fine, but ordering is no longer meaningful across the migration boundary.

### Added
- **Instance id `WP_INS_ID`**: range `100..=1123` (1024 instances) determines the instance segment of `wp_event_id`, so ids never collide across instances. The lookup path is identical to `WP_GLOBAL_TAGS`: process environment (`docker -e` / systemd) first, then `<work_root>/.env`, then `<work_root>/.warp_parse/.env`; when unset the default `100` is used and a WARN is logged.
- **Startup validation**: a non-numeric value, an out-of-range value (below 100 or above 1123), or a change after the first id was issued makes the process **fail to start** rather than silently fall back.

```bash
# multi-instance deployment: give every instance its own id
docker run -e WP_INS_ID=101 ...
# or write it into work root/.env
WP_INS_ID=101
```

### Note
- The per-second counter is capped at 4,194,304 (2x headroom over a single instance at 2M EPS); on exhaustion the logical second advances instead of stalling or wrapping, and a clock rollback reuses the last logical second so ids never repeat.
- **Downstream column types**: `wp_event_id` is a `u64` throughout and is emitted as a string — no signed integer is involved on the wparse side. Only a *signed* `BIGINT` column runs out after 2038-01-19; a string column or `BIGINT UNSIGNED` works until 2106. On a `VARCHAR` column lexicographic order only matches numeric order while the digit count is constant (ids go from 19 to 20 digits around 2044), so sort with `CAST(... AS BIGINT UNSIGNED)`.

## [0.36.1-alpha] - 2026-11-14

### Fixed
- **TCP/TLS sinks recover automatically after the receiver restarts** (upgraded to wp-motor v1.39.1 / wp-core-connectors 0.11.5, wp-labs/warp-parse#374): after a write failure the sender rebuilds the connection with a 1s→30s backoff (including the TLS handshake), so `wparse` no longer needs a restart once the receiver is back. Reconnects are capped at 5s, and shutdown on a broken link no longer fails on close_notify / drain.
- **`syslog` TCP sinks also self-heal**: `syslog` over TCP reconnects automatically once the receiver is back; UDP behaviour is unchanged.
- **TCP/TLS connections enable keepalive**: probes start after 30s idle, repeat every 10s, and three missed probes mark the link dead, so half-open connections are detected sooner.

### Note
- `drop_when_error = true` keeps its drop policy: records are still dropped and counted during the outage, but the breaker probe can now actually rebuild the link, so no manual restart is required.

## [0.36.0-alpha] - 2026-11-08

### Added
- **New WPL `xml(...)` structured type** (upgraded to wp-motor v1.39.0 / wp-lang 0.9.0): XML documents are parsed into fields by element path (`chars@url`, `chars@packet/sip`), independent of element order, with missing elements skipped silently. Undeclared elements are emitted as `chars` (drop them with `_@key`) and entities are decoded. This fits vendor logs that embed XML inside a JSON field (e.g. Sangfor probe, wp-labs/warp-parse#373): `chars@result | json_unescape() | (xml(...))`.
- **Metrics gain a `tenant_id` label** (upgraded to wp-connectors v0.24.0): `wparse_receive_data`, `wparse_parse_all` and `wparse_send_to_sink` now carry the `tenant_id` from the data, so multi-tenant deployments can split and aggregate per tenant in VM / Grafana. A missing value becomes an empty string, so old data and existing dashboards keep working.

### Fixed
- **The "star + preserve marker" separator pattern works again**: `{*(key=)}` / `{*(<tag>)}` now search forward and keep `key=` in the stream (previously they only matched at the current cursor and fell back to reading to end of line), restoring rules that rely on skipping a prefix.

## [0.35.3-alpha] - 2026-10-28

### Fixed
- **`max_size = "10MB"` no longer fails with a type error**: upgraded to wp-motor v1.38.3. The built-in `file_*` connector templates no longer ship default values for `max_size` / `roll_compress` (they stay in `allow_override` only), so the merge-time type check no longer rejects the documented string size form.

## [0.35.2-alpha] - 2026-10-28

### Fixed
- **Cleared the `zstd` advisories**: upgraded to wp-motor v1.38.2 (`wp-connector-utils 0.5.1`) plus `include-flate 0.3.5`, so the dependency tree now uses only `zstd 0.14.3` / `zstd-safe 8.2.0` (no 0.13.x); this covers `RUSTSEC-2026-0391` / `0398` / `0403`.

## [0.35.1-alpha] - 2026-10-28

### Changed
- **Upgraded to wp-motor v1.38.1**: the `zip` dependency used for rotated-file archives is now 9.1, clearing `RUSTSEC-2026-0367` / `0368` / `0369` (extraction-only, and this project only writes archives), and dropping the `zopfli` dependency.

## [0.35.0-alpha] - 2026-10-28

### Added
- **File sinks can roll by size and compress archives** (upgraded to wp-motor v1.38.0): new `max_size` (max bytes per file, accepts `10MB` / `1GiB`, `0` disables rolling), `max_rolls` (number of rotated files to keep, default `3`) and `roll_compress` (`none` / `gzip` / `zip`).
  - When a write would exceed the limit the sink rotates first; rotated files are named `out.dat.1` / `out.dat.1.gz` / `out.dat.1.zip`, and the oldest file beyond `max_rolls` is deleted.
  - Rotation flushes and rebuilds the compression/encryption stream, so every rotated file can be unpacked independently. Archive compression runs on a blocking thread and falls back to an uncompressed archive on failure, so no data is lost.
  - `protocol = "arrow"` does not support rolling; setting `max_size` / `max_rolls` / `roll_compress` is a configuration error.

### Note
- Existing projects must add `max_size` / `max_rolls` / `roll_compress` to the connector `allow_override` list to use them.

## [0.34.2-alpha] - 2026-10-27

### Added
- **Upgraded to wp-motor v1.37.1**, which fixes the loss of instance-level global tags in projects that use OML (see below).

### Fixed
- **`WP_GLOBAL_TAGS` was lost when `sink_group.oml` was configured**: OML rebuilds records from the model output, so tags stamped during parsing disappeared from the output. Global tags are now re-applied after the transform, making `oml = ["..."]` projects produce the same field set as projects without OML.
- **Global tags now take precedence**: when a tag name collides with a model constant or a sink `tags` entry, exactly one field is kept and it carries the `WP_GLOBAL_TAGS` value (no duplicate keys). OML failure records sent to the error sink also carry global tags.

## [0.34.1-alpha] - 2026-10-26

### Added
- **Upgraded to wp-motor v1.37.0**, which carries the two rescue-path fixes below.

### Fixed
- **Rescue replay could target the wrong sink group**: replay matched targets by sink name only, so same-named sinks in different groups (all named `[0]` by default) became candidates and rescue data was diverted to another group depending on channel headroom. The group is now parsed from the rescue file path and matched together with the name.
- **Replay treated backpressure as a sink failure**: a full dispatcher channel was reported as a send failure and triggered candidate failover, which amplified the misrouting above and could abort the whole rescue file. It is now retried on the same candidate; only real errors (e.g. a closed channel) fail over.
- **Rescue lifecycle logs were invisible**: `rescue file finalized`, `recovered from send failures` and `breaker open, skipped` are now WARN level and emitted once per outage instead of being swallowed by the 60s rate limit.

## [0.34.0-alpha] - 2026-10-25

### Changed
- **Removed `[admin_api.auth].mode` from the admin API config**: bearer token is the only auth scheme, so the field carried no information. Generated and migrated configs no longer write `mode`, and `[admin_api.auth]` now contains only `token_file`.
  - Configs that still contain `mode = "bearer_token"` fail to load with an `unknown field` error; delete the line.
- **Upgraded to wp-motor 1.35.0**.

## [0.33.0-alpha] - 2026-10-23

### Added
- **Configurable runtime state directory**: new `[runtime].state_dir` (in `wparse.local.toml` or `conf/wparse.toml`) and a `--state-dir` flag. The default is still `<work_root>/.run`, so existing projects need no change.
  - The pid file, single-instance lock, `rule_mapping.dat`, `authority.sqlite`, and the `project_remote` cache/backup/state all follow that directory; the work root can be mounted read-only and containers can keep state on a dedicated volume.
  - Precedence: `--state-dir` > `wparse.local.toml` > `conf/wparse.toml` > `.run`. The daemon logs the effective directory at startup.
  - Invalid values fail at startup: the work root itself, an ancestor of it, a `project_remote`-managed directory (`conf`/`models`/`topology`/`connectors`), or an unresolved `${VAR}`.
- **Admin API token tools**: `wpadm token generate|show|check`; clients can read the token from `--token-env` or `$WPARSE_ADMIN_TOKEN`, which fits containers and CI.

### Changed
- **Token file permissions use a security floor**: `0600`/`0640`/`0440`/`0444` are accepted, so read-only Docker/Kubernetes secret mounts work; group/other-writable files are still rejected. Symlinks are followed but the resolved target is validated (Kubernetes projected secrets).
- **`/admin/v1/runtime/status` now returns `token_fp`** (first 8 hex chars of the token's SHA-256, never the token). The daemon also logs it at startup so operators can confirm both sides use the same token.
- **Upgraded to wp-motor 1.34.0**.

### Fixed
- An empty or multi-line token file is now a startup error; previously it silently produced a token that could never match.
- Unauthorized-request logging is rate limited (10s window) so an unauthenticated scanner cannot flood the log.

## [0.32.4-alpha] - 2026-10-22

### Fixed
- **Migration no longer rewrites the admin API token path**: when moving legacy `[admin_api]` into `wparse.local.toml`, `wproj conf update` now preserves the original `token_file` (for example a project-local `runtime/admin_api.token`), so the daemon does not read a different token and return 401.

## [0.32.3-alpha] - 2026-10-22

### Fixed
- Fixed a port-reservation race in the daemon integration tests so the admin API and the TCP source always use different ports in CI.

## [0.32.2-alpha] - 2026-10-22

### Fixed
- **Default sample WPL rule was unparsable**: `docker/default_setting/models/wpl/parse.wpl` used legacy syntax that the current parser rejects, so the default project started with no WPL rules. It now uses a valid nginx example. The daemon integration test readiness timeout was raised to 60s to avoid slow-CI false negatives.

## [0.32.1-alpha] - 2026-10-22

### Fixed
- **Model files could be missing after a remote sync**: the remote cache checkout now uses a hard reset, so directories such as `models/` are fully restored before syncing. This fixes daemon startup reporting "no WPL rules found" on some environments.

## [0.32.0-alpha] - 2026-10-22

### Changed
- **Admin API config moved out of the remote-managed tree**: `[admin_api]` now lives in `wparse.local.toml` at the project root instead of `conf/wparse.toml`. Infra sync replaces `conf/` wholesale, which used to reset `admin_api.bind` to the remote template value on every publish and break remote control.
  - Precedence: `wparse.local.toml` > legacy `[admin_api]` in `conf/wparse.toml`.
  - `wproj init` creates the local overlay; `wproj conf update` migrates legacy settings before syncing.
  - Unmigrated projects still work with a startup warning.

### Dependencies
- Upgraded `wp-motor` `v1.32.0` → `v1.33.0` (`wproj init` no longer writes `[admin_api]` into `conf/wparse.toml`).

## [0.31.1] - 2026-10-21

### Fixed
- **Failed events were attributed to the catch-all rule**: in `wp-motor`'s `parse_event`, every `DataError` on the `Err` branch overwrote the candidate unconditionally, so an event that failed everywhere was almost always attributed to the trailing `#[late]` catch-all, and the `depth` reported in `missed_packets` degraded to `1`. Attribution now uses the consumed ratio and picks the rule that actually got furthest; on equal progress the earlier candidate with the higher hit rate wins.
  - The same change removed the dead code `MultiParser::hit_count_sort()` / `WplPipeline.access_cnt`.

### Dependencies
- Upgraded `wp-motor` `v1.31.0` → `v1.32.0` (ratio-based miss attribution).
- `wp-lang` `0.8.1` → `0.8.2` (adds `WplEvaluator::proc_ref_progress` / `ParseProgress`).

## [0.31.0] - 2026-10-20

### Added
- **`#[late]` tiering for catch-all rules** (via `wp-motor v1.31.0`): rules annotated `#[late]` still take part in `parse_event` auto-matching, but are **always ordered after normal rules**; the ordering key becomes `(late, hit_cnt desc, index asc)` — within the late tier it is still hit-count descending, but a high hit count can no longer promote a rule across tiers.
  - Fixes catch-all rules (e.g. `(chars\0)`) being promoted ahead of specific rules once their hit count grows, so they stop stealing events.
  - Assembly (`MultiParser::new`) performs a fixed tier split up front, so file declaration order no longer matters before the first `OPTIMIZE_TIMES` window.
  - When declared together with `#[no_match]`, `no_match` wins (the rule is never auto-matched).
- **Instance-level global tags**: reads `WP_GLOBAL_TAGS` at startup (`owner_id=team-a,env=prod` or JSON) and stamps them onto every successfully parsed record.
  - Adds `<work_root>/.env` / `<work_root>/.warp_parse/.env` loading (process env wins; `.env` never overrides).
  - Adds `warp_parse::load_instance_env()`; `wparse` loads it before building `WpApp`.

### Changed
- **Dependency `wp-motor v1.31.0`**: `wp-engine` / `wp-config` / `wp-cli-core` / `wp-proj` are aligned on `v1.31.0`. Both `#[late]` and `WP_GLOBAL_TAGS` are implemented inside `wp-engine`; `warp-parse` itself does not call the new APIs, so the feature requires this version (or bumping those git tags together).

## [0.30.0] - 2026-10-17

### Added
- **Inline OML masking**: `mask` / `hash` / `tokenize` / `remove` arrive with `wp-motor` 1.30.0 and are written directly in assignment pipes, so every sink only ever sees masked data.
  - `mask(kind)` supports IP, mobile, ID card, e-mail, domain, name, address, company, key/message and free text; `mask(ip)` maps to a reserved address pool, so the output is still a valid IP and can keep being joined / grouped by.
  - `hash([algo])` gives same-in/same-out HMAC (SHA-256/SHA-1/MD5); `tokenize()` produces a reversible token (reversal is done by a separate tool); `remove` drops the field.
  - Works inside `object { ... }` and on batch targets (e.g. `*_mail : chars = read() | mask(mail)`); `fmt` / `match` / `select` expressions also accept pipes.
- **Zero-config masking keys**: `mask` / `hash` use `pii_salt`, `tokenize` uses `pii_key`, loaded from `.warp_parse/sec_key.toml` (`sec_pii_salt` / `sec_pii_key`); neither the OML nor `wparse.toml` needs any key configuration.

### Changed
- **Dependencies**: `wp-motor` v1.29.0 → v1.30.0 (`wp-engine` / `wp-config` / `wp-oml` / `wp-cli-core` / `wp-proj` in sync).
- Masking is fail-closed: on a missing/empty key or a type mismatch no original value is emitted; `mask(ip)` only allows a development-time downgrade with an explicit `allow_unsalted:true`.

## [0.29.1] - 2026-10-14

### Fixed
- **TCP source head-of-line blocking (wp-labs/warp-parse#367)**: via `wp-core-connectors` 0.10.0 → 0.10.2, a half frame or a long record on one connection no longer blocks reads on the others; the change also bundles error isolation, length-prefix caps/overflow, EOF trailing-line handling and acceptor decoupling.

### Changed
- **Dependencies**: refreshed `Cargo.lock` (`wp-core-connectors` 0.10.2 plus several transitive updates).

## [0.29.0] - 2026-10-12

### Changed
- **Dependencies**: `wp-motor` v1.28.0 → v1.29.0 and `wp-connectors` v0.22.0 → v0.23.0; both move to `wp-specs` 0.12 → 0.13 (`ParamMap` upgraded to `wp-connector-api` 0.14), so the dependency graph no longer carries two `wp-connector-api` versions (0.13 + 0.14).

## [0.28.0] - 2026-10-12

### Changed
- **Moved to the `orion-error` 0.9 generation**: `orion-error` 0.8 → 0.9, `orion_conf` 0.7 → 0.8, `orion-sec` 0.6 → 0.7, `orion-variate` 0.13 → 0.14.
- **Dependencies**: `wp-motor` v1.27.0 → v1.28.0, `wp-connectors` v0.21.0 → v0.22.0, `wp-connector-api` 0.13 → 0.14, `wp-parse-api` 0.12 → 0.13, `wp-conf-base` 0.6 → 0.7, `wp-log` 0.4 → 0.5, `wp-error` 0.12 → 0.13, `wp-knowledge` 0.18 → 0.19, `wp-self-update` 0.3 → 0.4.

### Fixed
- **`wproj check` now validates OML as a whole file**: via `wp-motor` 1.28.0, the OML component runs every `.oml` file through the official parser with a full-consumption check — multi-line syntax errors, a missing `name`, and trailing content (e.g. a stray `def label_for(...)` at the end of a file) are all reported with `file:line:column`; “duplicate model name” and “undeclared rule” are downgraded from hard failures to warnings so they stay distinguishable from real syntax errors (wp-labs/warp-parse#366).

## [0.27.1] - 2026-09-26

### Added
- **TCP connector TLS and compression/encryption**: via `wp-motor` 1.27.0 (`wp-core-connectors` 0.8 → 0.9), `tcp_src` / `tcp_sink` support TLS; the `tcp` / `file` connectors support `compression` (gzip/zstd) + `encryption` (aes-256-gcm / sm4-gcm, including Chinese SM4-GCM).

## [0.27.0] - 2026-09-22

### ⚠️ BREAKING CHANGES
- **Syncs `wp-motor` 1.27.0**: the integer type is renamed `Value::Digit` → `Value::Int` and `DataType::Digit` → `DataType::Int` (serde wire tag `"digit"` → `"int"`, `Field::from_digit` → `from_int`); OML/condition type rendering follows and becomes `int` (e.g. `cpu_free : digit` → `cpu_free : int`). Parsing still accepts `digit`, and WPL rules still render `digit`.

### Added
- **`wparse daemon` single-instance protection**: takes a `flock` on `<work-root>/.run/.lock` at startup, so a second instance on the same work root refuses to start (wp-labs/warp-parse#365).

### Changed
- **Dependencies**: `wp-motor` v1.26.0 → v1.27.0, `wp-knowledge` 0.16 → 0.18, `wp-error` 0.11 → 0.12, `wp-connectors` v0.20 → v0.21, `wp-connector-api` 0.12 → 0.13, `git2` 0.20 → 0.21, `rand` 0.9 → 0.10, `serial_test` 3.2 → 4.0.

## [0.26.0] - 2026-09-08 (stable, consolidated from the 0.25.4–0.25.22 series)

### Added
- **OML intranet enrichment and IP masking**: `intranet_ip` (LAN/WAN), `access_direct` (access direction L2L/L2W/W2L/W2W), `intranet_replace` (mask intranet IPs with a same-family placeholder or an explicit value) and `on_fail` fallback; intranet networks are configured as knowledge in `knowdb.toml [intranet_nets]`.
- **OML time and data organisation**: the six `Time::to_ts` / `from_ts` functions (seconds/millis/micros, optional `zone`); nested `object {}`, `array {}` aggregation, and `static` blocks supporting nested objects/arrays.
- **OML SQL enhancements**: `select` supports `order by` / `limit`; `from <provider>.<schema>.<table>` routes across multiple SQL providers (PostgreSQL/MySQL); PostgreSQL `postgres_session` performs connection-level initialisation to stabilise execution plans.
- **Parser**: `wp_event_md5` event-fingerprint field (configurable / can be disabled); `copy_event_parse` emits an independent side record routed to its own sink by target rule; `#[no_match]` rule declaration.
- **Sink**: JSON/CSV output carries the `wp_stream_tag` / `wp_event_id` runtime metadata fields by default, with group-level `wp_meta_disable`.
- **CLI and project**: `wproj` renamed to `wpadm` (backward-compatible alias kept); `wpgen` supports `[models].wpl` directory configuration and connector parameter type validation.

### Changed
- **Throughput and parsing speed-ups**: Kafka Source batch receive (wp-connectors v0.20); TCP source read throughput fix (v0.8.3 → v0.8.4, ~194k/s → ~506k/s); auto rate-limit convergence at rate=0 (parse_to_blackhole short run of 300k lines ~5.5s → ~1.5s).
- **Structured error messages**: OML/config load failures point at the concrete file and parse position.
- **Dependencies**: `wp-motor` v1.22.6 → v1.25.14, `wp-knowledge` v0.13 → v0.16.3, `wp-connectors` v0.14 → v0.20, `wp-core-connectors` v0.3.3 → v0.8.4, `wp-lang` / `wp-primitives` in sync.

### Fixed
- String → IP auto-conversion supports IPv6, and empty/invalid input is no longer passed through as a string (wp-labs/warp-parse#358); normal missing fields / empty values no longer spam warnings and parse diagnostics (wp-labs/warp-parse#360).
- `ip_to_biguint` results used as SQL parameters now hit the local cache, so identical queries no longer revisit the database (wp-labs/warp-parse#359).
- Invalid arguments to nested `object` / `read` / `take` in OML are no longer silently dropped (they fail at load time); `time_timestamp` parses the number `0` as Unix epoch; WPL `ip` supports IPv4-mapped IPv6 parsing.

> See the 0.25.4–0.25.22 tags for the incremental history.

## [0.25.16] - 2026-08-12

### Added
- **Multiple SQL provider support**: synced `wp-motor v1.25.8` and `wp-knowledge 0.16` — `knowdb.toml` supports multiple PostgreSQL/MySQL databases via `[[provider.sqldb]]` (each with an optional `name`; unprefixed queries hit the default DB); OML queries route to a specific DB via the `from <provider>.<schema>.<table>` prefix; `uses_external_provider_only` recognizes the new `[provider.sqldb]` / `[[provider.sqldb]]` / `[provider.redis]` config formats.

### Dependencies
- Upgraded `wp-motor` `v1.25.7` → `v1.25.8` (multi-SQL-provider routing + new-format probe).
- `wp-knowledge`: switched to local path (published `0.16.0`, includes multiple SQL provider support).

## [0.25.15] - 2026-08-11

### Changed
- **Error reporting enhancement**: synced `wp-motor v1.25.7` — OML/config load failures now point to the concrete file and parse error instead of a generic "配置错误" (`IntoRunError` keeps the inner `Syntax`/`NotFound`/`Other` message as detail); OML parse errors render as structured `file:`/`error:`/`at:` lines, dropping the misleading operation-name location and generic cause.


## [0.25.14] - 2026-08-10

### Fixed
- **OML nested object member silent drop**: fix nested `object` members (and following siblings) being silently dropped on parse failure while load still succeeded; `oml_map()` now verifies the body is fully consumed so an invalid member fails the whole OML; adds `pipe` member support (`NestedAccessor::Pipe`); target-list parsing tolerates whitespace around commas.
- **OML read/take arg silent drop**: fix invalid args inside `read(...)`/`take(...)` being silently ignored; the paren scope is now verified fully consumed and leftover content fails the whole OML.

## [0.25.13] - 2026-08-09

### Fixed
- **`time_timestamp` parses `0` as Unix epoch**: fix `time_timestamp` field type rejecting the digit `0` (the parser required fixed 10/13/16-digit lengths). `0` now parses as Unix epoch (`1970-01-01 00:00:00 UTC`); 1–9 digit integers parse as seconds; 10/13/16-digit second/millisecond/microsecond behavior is unchanged; 11–12 digit values now fail cleanly instead of partially consuming.

## [0.25.12] - 2026-08-08

### Added
- **OML/Time timestamp functions**: synced `wp-motor v1.25.4`; new `Time::from_ts`/`from_ts_ms`/`from_ts_us` (seconds/millis/micros → time), inverse of `to_ts`/`to_ts_ms`/`to_ts_us`; all six functions accept an optional `zone` (default UTC+8), with out-of-i32-range or `|zone| > 23` rejected at parse time and invalid zones falling through unchanged.

### Changed
- **Dependencies**: Upgraded `wp-motor` `v1.25.3` → `v1.25.4` (incl. `wp-engine`/`wp-config`/`wp-cli-core`/`wp-proj`).

## [0.25.11] - 2026-08-05

### Added
- **OML intranet enrichment**: synced `wp-motor v1.25.2`; new `intranet_ip` (LAN/WAN), `access_direct` (access direction), `on_fail` (fallback) functions; pipe-source extension supports `access_direct(a,b) | on_fail('x')`. Intranet networks are managed as knowledge by wp-knowledge (`knowdb.toml [intranet_nets]`), checkable via `wproj check`.
- **English short output**: `intranet_ip` → `LAN`/`WAN`, `access_direct` → `L2L`/`L2W`/`W2L`/`W2W` (L=LAN, W=WAN, 2=to).
- **OML nested objects & object arrays**: synced `wp-motor v1.25.3` (#346); `object { ... }` sub-values accept nested object literals; new `array { ... }` aggregate for object/value literal arrays; static blocks support nested object/array literals.

### Fixed
- **IPv4-mapped IPv6 parsing**: synced `wp-primitives 0.2.1`; fixes the WPL `ip` field mis-rejecting `::ffff:a.b.c.d` IPv4-mapped IPv6 addresses (previously such addresses fell into miss).

### Changed
- **Dependencies**: Upgraded `wp-motor` `v1.25.1` → `v1.25.3` (incl. `wp-engine`/`wp-config`/`wp-cli-core`/`wp-proj`), `wp-primitives` → `0.2.1`.

## [0.25.10] - 2026-08-05

### Changed
- **Dependencies**: Upgraded `wp-motor` `v1.23.8` → `v1.25.1` (incl. `wp-engine`/`wp-config`/`wp-cli-core`/`wp-proj`), aligning dependency versions: `wp-error` `0.10` → `0.11`, `wp-knowledge` `0.14` → `0.15` (fixes the `RunReason` type-conversion compile error caused by coexisting `wp-error` versions).

## [0.25.7] - 2026-07-11

### Added
- **Sink/Metadata**: Synced `wp-motor v1.23.6`; JSON/CSV sink group output now emits fixed runtime metadata fields `wp_stream_tag` and `wp_event_id` by default. Added group-level `sink_group.wp_meta_disable` to hide selected metadata fields, for example `["wp_stream_tag", "wp_event_id"]`.
- **Benchmarks**: Synced the `sink_wp_meta` benchmark coverage for metadata output and disable behavior.

### Changed
- **Dependencies**: Upgraded `wp-motor` `v1.23.5` → `v1.23.6`, then `v1.23.6` → `v1.23.7`.
- **Dependencies**: Upgraded `wp-connectors` `v0.15.8` → `v0.17.0`.
- **Sink/Runtime**: Runtime metadata injection now happens once at the `SinkDispatcher`/sink_group boundary; single-owner records use `Arc::try_unwrap` to avoid unnecessary `DataRecord` clones.
- **Config/Sinks**: `stream_tag_field` is source-only and is rejected from sink/wpgen output params. `wp_meta_disable` is group-level only; connector-facing sink specs filter runtime-only metadata params before validate/build.

## [0.25.6] - 2026-07-08

### Changed
- **Dependencies**: Upgraded `wp-connectors` `v0.15.6` → `v0.15.8`

## [0.25.5] - 2026-07-06

### Added
- **wpgen/Config**: `wpgen.toml` now supports `[models]` section with `wpl` field to specify WPL rule/sample directory, matching `wparse.toml` semantics. Priority: `--wpl` CLI > `[models].wpl` > default `./models/wpl/`. Invalid/empty directory causes startup error.
- **Connector/Validate**: `merge_params` / `merge_source_params` / `merge_params_with_allowlist` now perform parameter type validation (`json_type_label`). Config values with mismatched types (e.g. `port = "9801"` string overriding integer default) cause errors instead of silent fallback.

### Changed
- **Dependencies**: Upgraded `wp-motor` `v1.23.4` → `v1.23.5`

### Fixed
- **wpgen**: `validate_wpl_dir` now recursively searches subdirectories for `.wpl` files (previously only scanned top-level, nested WPL rules were not validated)

## [0.25.4] - 2026-07-05

### Changed
- **Dependencies**: Upgraded `wp-motor` `v1.23.3` → `v1.23.4`
  - `wpadm` toolchain (`data stat/validate/check`, `sources list/route`) supports directory-based source format (auto-scan `topology/sources/*.toml` when `wpsrc.toml` is absent)
  - Fixed clippy `collapsible_if` / `unused_imports` warnings
- **CLI**: Binary renamed `wproj` → `wpadm`; `wproj` kept as backward-compat symlink (`wproj → wpadm`)
  - `Dockerfile` / `setup.sh` / `release.yml` updated accordingly
  - `_gal/work.gxl` removed old `wproj` binary copy
- **Dependencies**: Upgraded major dependencies
  - `wp-motor`: `v1.22.6` → `v1.23.4`
    - Added Redis Knowledge Provider support (`knowdb.toml` → `[provider.redis]`)
    - Removed standalone `arrow-file` / `arrow-ipc` sink backends, unified into file/tcp sink
    - Upgraded `shadow-rs` 1.5 → 2.0, `wp-core-connectors` 0.3.3 → 0.5
    - Fixed `wproj init` template compatibility, `ip4_to_int` IPv6 handling, etc.
  - `wp-connectors`: `v0.14.2` → `v0.15.6`
  - `wp-knowledge`: `v0.13.0` → `v0.14.2`

## [0.24.11] - 2026-06-25

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.8` to `v1.22.9`, syncing release tag / origin head resolution fixes and infrastructure updates.
- **Dependencies**: Upgraded `wp-lang` from `0.3.3` to `0.3.5`, syncing `kvarr_raw`, `kvarr` duplicate key lazy handling, parser-only performance benchmarks, and WPL doc updates.
- **Lockfile**: Refreshed transitive dependency versions in `Cargo.lock`.

### Fixed
- **Project Remote**: Fixed robustness in `project_remote` when resolving local tags, origin URLs, and remote HEAD targets, avoiding misjudgments or errors in certain Git states.

## [0.24.10] - 2026-06-25

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.8` to `v1.22.9`, syncing sink batch success-path record ID overhead benchmarks and lightweight error log path adjustments.
- **Dependencies**: Upgraded `wp-lang` from `0.3.3` to `0.3.4`, syncing parser-only performance benchmark suite, empty pipe fast path, and quoted `chars` parse hot-path optimization.

## [0.24.9] - 2026-06-23

### Added
- **Source Rate Limit**: Synced upstream `wp-motor v1.22.7`, adding global source-side input rate limiting; `performance.rate_limit_rps = 0` enables auto rate-limiting, `> 0` sets a shared fixed EPS cap for all sources.
- **Memory Profiles**: Added unified memory profile support, controllable via `WP_MEMORY_PROFILE=standard|low|throughput` to tune runtime queues, watermarks, batch sizes, and network/file buffer memory parameters.

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.6` to `v1.22.7`.
  - Default `performance.rate_limit_rps` changed from fixed value to `0` (auto).
  - Auto rate-limiting dynamically adjusts input rate based on picker pending watermark, parser backpressure, and RSS growth protection.
  - Source rate-limiting wait moved before entering pending, reducing pending/RSS inflation under rate-limited scenarios.
  - Benchmark `wparse.toml` uses `${RATE_LIMIT_RPS:0}`, benchmark scripts default to syncing wparse rate limit with input rate.
- **DebugView**: Debug output changed to bounded queue; records drop count and sample alerts when full, avoiding unbounded queue RSS growth.

## [0.24.8] - 2026-06-19

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.4` to `v1.22.6`
  - Generator send path now uses dynamic batch sizing (`BatchSizePolicy`), `wpgen` CPU ~300% → ~15% on TCP sink
  - Fixed `wp-core-connectors` crate name references (hyphens → underscores)

## [0.24.7] - 2026-05-26

### Changed
- **Dependencies**: Upgraded `wp-lang` from `0.3.2` to `0.3.3`.

## [0.24.6] - 2026-05-26

### Changed
- **Dependencies**: Upgraded `wp-connectors` from `v0.14.0` to `v0.14.2` (v0.14.1 added DamengDB Source/Sink support; v0.14.2 moved dmdb feature to wp-connectors-exp category); upgraded `wp-lang` from `0.3.1` to `0.3.2` (fixed kvarr `<[,]>` not raising an error when log data is missing or empty).

### Fixed
- **Event ID**: Fixed `wp_event_id` issue to ensure correct event ID generation.

## [0.24.5] - 2026-05-22

### Changed
- **Dependencies**: Upgraded `wp-model-core` from `0.8.7` to `0.8.9`; upgraded `tokio` from `1.52.2` to `1.52.3`, `openssl` from `0.10.79` to `0.10.80`, `serde_json` from `1.0.149` to `1.0.150`, `aws-lc-rs` from `1.16.3` to `1.17.0`, `os_info` from `3.14.0` to `3.15.0`, and other transitive dependencies.

### Fixed
- **Model Core**: Fixed `wp-model-core` related bug.

## [0.24.4] - 2026-05-19

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.3` to `v1.22.4`, pulling in the `ip4_to_int` fix — added string IPv4 address parsing support, IPv6 addresses now return Null instead of silently passing through unchanged.

## [0.24.3] - 2026-05-18

### Added
- **SQL/Route**: Added SQL query table-name routing to local SQLite or external Provider — supports `[[tables]]` and `[provider.tables]` configuration in `knowdb.toml`, automatically resolves table names from `FROM` clauses and dispatches queries.
- **KnowDB/Config**: Added `uses_external_provider_only()` check; pure external provider configurations no longer delete local authority files.

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.2` to `v1.22.3`, pulling in SQL routing, KnowDB external Provider support, `sanitize_sql_body` sub-query and alias syntax enhancements, and related improvements.

## [0.24.2] - 2026-05-13

### Added
- **Sinks/Sync**: Pulled in upstream `wp-motor` sink batch write methods (`send_to_sink_batch`, `try_send_to_sink_batch`) to reduce backpressure from excessive statistical slicing.

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.22.1` to `v1.22.2`, bringing sink batch write capabilities.

## [0.24.1] - 2026-05-12

### Fixed
- **OML/SQL**: Pulled in upstream fix to skip unnecessary remote calls when all SQL parameters are Null.
- **OML/Extract**: Pulled in upstream fix so `SingleEvalExp` skips `Value::Null` when extracting fields, instead of creating target fields for null values.
- **OML/SQL**: Pulled in upstream knowledge base query bug fixes.

### Changed
- **Knowledge Base**: Pulled in upstream knowledge base query optimizations.
- **Dependencies**: Upgraded `wp-motor` from `v1.22.0` to `v1.22.1`, bringing OML/SQL query optimizations and knowledge base improvements.

## [0.24.0] - 2026-05-08

### Added
- **HTTP Source**: Added HTTP Source connector support (`http` feature), enabling data ingestion via HTTP.
- **Postgres Source**: Added Postgres Source feature inheritance support; low-version compatibility adaptation.
- **Project Remote**: Added dual-repo mode support (`[project_remote.models]` + `[project_remote.infra]`), allowing `models/` and `infra/` to sync independently from two separate Git repos via `--group models|infra`.

### Changed
- **Dependencies**: Upgraded `wp-motor` from `v1.20.0` to `v1.22.0`, pulling in: `take()` field priority fix, SQL `IN (...)` parameter binding fix, error handling chain optimization, `WarpProject::load()` semantic restoration, `stable_code` bilingual error hints, and `orion-error 0.8` upgrade adaptation.
- **Dependencies**: Upgraded `wp-connectors` from `v0.12.1` to `v0.14.0` (added HTTP Source, PostgreSQL Source connectors); upgraded `orion` family (`orion-error 0.6.3→0.8`, `orion-sec 0.4→0.5`, `orion-variate 0.11→0.12`, `orion_conf 0.5→0.6`); upgraded internal API packages (`wp-connector-api 0.8→0.9`, `wp-log 0.2→0.3`, `wp-error 0.8→0.9`); upgraded `shadow-rs 1.6.0→2.0`.
- **Error Handling**: 全面升级错误治理体系 — `orion-error` 升级到 `0.8` 主线，错误信息附带路径上下文，CLI 报错更完整可读。
- **Admin API**: Added listen address configuration; reload endpoint now supports `group` parameter for dual-repo mode; status endpoint returns per-group version info in dual-repo mode.

### Fixed
- **OML/Take**: Pulled in upstream fixes so `take(...)` can consume fields already produced in the target record and uses the correct priority when target and source records share field names.
- **OML/SQL Parser**: Pulled in upstream fixes for SQL parameter parsing around `group_concat(...)`, `string_agg(...)`, `IN (...)`, `take(field)`, and `__temp_var`.
- Fixed runtime stability issues in certain scenarios.

## [0.22.5] - 2026-04-26

### Changed
- **wproj/Check**: Significantly improved validation depth and breadth — added `wpgen` config checks (`output.connect`, `rule_root`, `sample_pattern`, `logging.file_path`); semantic-dict now validates empty words / duplicates / empty categories; missing source/sink directories, source files, and GLOB mismatches downgraded to warnings.
- **Dependencies**: Upgraded `wp-motor` to `v1.20.7`, bringing `wproj check` enhancements and validation chain improvements.
- **CLI Errors**: Unified `-q/--quiet` argument handling, improving quiet-mode diagnostics.

### Fixed
- **wproj/Check JSON**: Fixed stdout pollution of `--json` output.
- **wpgen/Schema**: Rejected missing `output.connect`; removed deprecated `mode` / `duration_secs` from examples.
- **wpgen/Level**: Supported compound log level format (e.g., `info,ctrl=info`).
- **Config/Panic**: Fixed panic when engine config contains unknown TOML fields (`with_source` → `with_struct_source`).
- **Project Loading**: wpgen.toml no longer blocks project loading when absent.
- **OML/WPL Lint**: Extra semantic checks changed to non-blocking lint.


## [0.22.4] - 2026-04-26

### Changed
- **Dependencies**: Upgraded `wp-motor` to `v1.20.6`, pulling in upstream improvements; upgraded `wp-knowledge` from `0.11.4` to `0.11.6`, improving MySQL/PostgreSQL knowledge-base connection stability and field type compatibility (added `BYTEA`, `ENUM`, `UUID` support etc.), with fine-grained connection pool configuration.

### Fixed
- **Security**: Fixed a potential panic in `load_sec_dict` caused by mismatched error types (`with_std_source` → `with_struct_source`), ensuring sec_key loading failures are reported gracefully instead of crashing.

### Added
- **Audit**: Added `.cargo/audit.toml` to ignore RUSTSEC-2023-0071 (rsa crate Marvin Attack timing side-channel — only affects loopback TLS which is disabled by default; low real-world risk, scheduled for re-evaluation on 2026-07-25).


## [0.22.3] - 2026-04-22

### Changed
- **Dependencies**: Upgraded `wp-motor` to `v1.20.5`, bringing stability improvements to diagnostics, config loading, and project-management flows.
- **Admin API**: Switched Admin API and client profile loading to the core engine config loader, reusing the standard environment and path resolution semantics.
- **CLI Errors**: Further unified error messages across `wparse`, `wpgen`, `wproj`, and `wprescue`; failures now preserve the main reason, related paths, and upstream clues more consistently so issues are easier to diagnose.
- **Project Management UX**: Further aligned error output across config loading, project remote operations, and project-management commands so similar failures are reported more consistently instead of being overly short in some paths and overly verbose in others.

### Fixed
- **wproj/Engine**: Improved error reporting for engine status/reload requests, token loading, header construction, and response decoding so failures surface more complete reasons instead of only a short failure message.
- **wproj/Conf Update**: Fixed overly short validation errors after config updates; validation failures now show a more complete chain so the actual failure point is easier to locate.
- **Project Remote**: Fixed error-chain handling in some remote project sync and state-persistence failure paths, avoiding cases where errors could be rewrapped incorrectly, lose useful details, or behave inconsistently.

## [0.22.2] - 2026-04-16

### Added
- **CLI Usage Docs**: Added tool-specific CLI documentation for `wparse`, `wpgen`, `wproj`, and `wprescue`, plus a shared index that maps common local-development, operations, and rescue workflows.
- **Operations/Overview Docs**: Added the new `overview/` and `operations/` documentation structure, including reorganized product overview, runtime admin usage, and remote project sync / hot reload SOP pages.

### Changed
- **Dependencies**: Upgraded remote `wp-motor` dependencies from `v1.20.0` to `v1.20.1`, and upgraded `wp-connectors` from `v0.12.1` to `v0.12.2`.
- **Victoria Templates**: Updated the Docker default sink connector templates for `victorialogs` and `victoriametrics` so their IDs, parameter names, and default endpoints match the latest connector definitions and use host-reachable `127.0.0.1` addresses.
- **Docs Layout**: Reorganized user-facing docs into `overview/`, `cli/`, and `operations/` sections; moved the runtime admin and remote project sync guides to the new paths and added fresh Chinese/English navigation pages.

## [0.22.0] - 2026-03-31

### Added
- **Self Update**: Added an install-capable `wproj self update` flow and a dedicated `warp-self-update` crate that centralizes manifest resolution, version comparison, asset download, installation, and rollback logic; supports `sha256` verification, rollback on failed health checks, and control flags such as `--yes`, `--dry-run`, and `--force`.
- **Admin API Dev Docs**: Added a standalone Admin API development guide covering `GET /admin/v1/runtime/status`, `POST /admin/v1/reloads/model`, request/response schemas, status codes, conflict handling, and `update/version` semantics.
- **Runtime Status**: Added `project_version` to Admin API `GET /admin/v1/runtime/status` and `wproj engine status` so callers can see which project configuration version is currently active in the work tree.
- **Reload Runtime**: Added structured reload results, event-driven drain, and the `reload_timeout_ms` configuration capability through the core engine upgrade.
- **OML Async Runtime**: Moved model loading and knowledge-backed queries onto async execution paths through the core engine and knowledge runtime upgrades.
- **Knowledge Runtime**: Added PostgreSQL and MySQL knowledge support, plus unified cache behavior and telemetry.
- **wproj/model**: Added the async OML model collection path to `wproj model route`.
- **Observability**: Added fixed metric labels and unified tag naming so monitoring systems can consume runtime metrics more consistently.
- **wp-connectors**: Pulled in VictoriaMetrics-related capability updates.
- **wp-lang**: Added `json_like` support.

### Changed
- **Remote Project Sync**: Standardized remote bootstrap on `wproj init --repo <REPO> [--version <VERSION>]`, removed `--remote`, and changed version resolution so flows without an explicit `--version` prefer the latest release tag and fall back to the remote default branch `HEAD` when no release tags exist. It also aligns parameter handling plus help and status output across `wproj conf update` and admin reload/update flows.
- **CLI/Paths**: Shortened source, sink, and rescue-related table output to a consistent relative-path style for better terminal readability.

### Fixed
- **Project Init Admin Token Path**: Fixed `wproj init` so that when the generated skeleton already contains `[admin_api]`, it normalizes the token path to project-local `runtime/admin_api.token` instead of preserving legacy `${HOME}/.warp_parse/admin_api.token`.

## [0.20.2] - 2026-03-20

### Fixed
- **orion-sec**: Updated `orion-sec` to keep `sec_key` handling consistent.

## [0.20.1] - 2026-03-16

### Fixed
- **Event ID**: Pulled in upstream `wp-motor` fixes to unify `wp_event_id` generation and avoid duplicate IDs after runtime restarts.
- **Kafka Source**: Pulled in the upstream `wp-connectors` fix so Kafka source events use the shared `wp_event_id` generator instead of a process-local counter.

## [0.20.0] - 2026-03-12

### Added
- Added HTTP sink support.
- Added Elasticsearch sink support.
- Added Postgres sink support.
- Added Doris sink support.
- Added ClickHouse sink support.

### Changed
- **wp-motor**: Upgraded core engine dependency from `v1.17.8` to `v1.18.0`.
- **Dependencies**: Migrated core dependency stack to newer major lines (`orion-error 0.6`, `wp-connector-api 0.8`, `wp-error 0.8`, `wp-log 0.2`, etc.).
- **Dependencies**: Pulled in additional dependency refreshes such as `rand 0.10` and `toml 1.0`.
- **Runtime Connectors**: Temporarily skipped community external connector factory registration with warning logs to avoid API mismatch during dependency transition.

### Fixed
- **Error Handling**: Adapted to `orion-error 0.6` (`UvsFrom`/`from_*`) and unified error-context attachment behavior.

## [0.18.4] - 2026-03-04

### Changed
- Upgraded `wp-motor` core engine from v1.17.5 to v1.17.6
- `wp-motor` v1.17.6 mainly improves observability and statistics (backpressure metrics, aggregation semantics fixes, hot-path optimization), and fixes parser shutdown and recovery failover stability

## [0.18.3] - 2026-02-27

### Changed
- Upgraded `wp-motor` core engine from v1.17.4-alpha to v1.17.5-alpha
- Upgraded `wp-connectors` from v0.7.7-beta to v0.7.8-beta
- Updated project dependencies to latest versions

## [0.18.2] - 2026-02-20

### Changed
- Upgraded `wp-motor` core engine from v1.17.0-alpha to v1.17.4-alpha with key improvements:
  - **Sinks/Buffer**: Added sink-level batch buffer with configurable `batch_size` parameter; small packages enter pending buffer for periodic flushing, large packages automatically bypass for direct sending (zero-copy)
  - **Sinks/Config**: Added `batch_timeout_ms` configuration (default 300ms) to control periodic buffer flush interval
  - **Sinks/File**: Removed `BufWriter` and `proc_cnt` periodic flush, now writes directly to `tokio::fs::File`; upstream batch assembly makes userspace buffering redundant
- Upgraded `wp-connectors` from v0.7.6-beta to v0.7.7-beta with the following changes:
  - **Doris**: Use the new protocol
  - Updated `reqwest` from 0.12 to 0.13
  - Updated `env_logger` from 0.10 to 0.11

## [0.18.1] - 2026-02-13

### Changed
- Upgraded `wp-motor` core engine from v1.17.0-alpha to v1.17.2-alpha with key improvements:
  - **wp-lang**: `kv`/`kvarr` key parsing now supports bracket characters `()`, `<>`, `[]`, `{}`

## [0.18.0] - 2026-02-12

### Changed
- Upgraded `wp-motor` core engine from v1.15.5 to v1.17.0-alpha with key improvements:
  - **OML Match**: Added OR condition syntax `cond1 | cond2 | ...` for match expressions, supporting single-source and multi-source matching, compatible with both value and function matching
  - **OML Match**: Multi-source match now supports any number of source fields (no longer limited to 2/3/4)
  - **OML NLP**: Added `extract_main_word` and `extract_subject_object` pipe functions for Chinese text analysis
  - **OML NLP**: Added configurable NLP dictionary system, supporting custom dictionary via `NLP_DICT_CONFIG` environment variable
  - **WPL Features**: Added separator pattern syntax `{…}` with wildcards (`*`, `?`), whitespace matchers (`\s`, `\h`, `\S`, `\H`) and preserve groups `(…)` for expressing complex separator logic in a single declaration
  - **Bug Fixes**: Fixed kvarr pattern separator parsing

## [0.17.1] - 2026-02-09

### Changed
- Upgraded `wp-motor` core engine from v1.15.1 to v1.15.5 with key improvements:
  - **Documentation**: Added complete English WPL grammar reference documentation
  - **Performance**: OML batch processing performance improved by 12-17%
  - **Performance**: OML zero-copy optimization, multi-stage pipeline performance improved up to 32%
- Updated project dependencies to latest versions

## [0.17.0] - 2026-02-07

### Changed
- Upgraded `wp-motor` core engine to v1.15.1 with the following key changes:
  - **WPL Features**: Added `not()` wrapper function for inverting pipe function results
  - **WPL Features**: Added `not()` group wrapper for negative assertion in field parsing
  - **OML Features**: Introduced `static { ... }` sections for model-scoped constants and template caching to improve performance
  - **OML Configuration**: Added `enable` configuration option to support disabling OML models
  - **Sinks/File**: Added `sync` parameter to control disk flushing strategy (high-performance mode vs data safety mode)
  - **Sinks/File**: Removed proto binary format support; supported formats: json, csv, kv, show, raw, proto-text
  - **Bug Fixes**: Fixed `sync` parameter not forcing data to disk
  - **Bug Fixes**: Fixed type checking bug in WPL pipe functions `f_chars_not_has` and `chars_not_has`
- Updated project dependencies to latest versions

## [0.16.1] - 2026-02-05

### Changed
- Upgraded `wp-motor` core engine to v1.14.1-alpha with the following key changes:
  - **WPL Pipe Processor**: Added `strip/bom` processor for removing BOM (Byte Order Mark) from data
    - Supports UTF-8, UTF-16 LE/BE, and UTF-32 LE/BE BOM detection and removal
    - Fast O(1) detection by checking only first 2-4 bytes
    - Preserves input container type (String → String, Bytes → Bytes, ArcBytes → ArcBytes)

## [0.16.0] - 2026-02-04

### Changed
- Upgraded `wp-motor` core engine to v1.14.0 with the following key changes:
  - **WPL Functions**: Added `starts_with` pipe function for efficient string prefix matching
  - **OML Pipe Functions**: Added `starts_with` function for prefix matching in OML query language
  - **OML Pipe Functions**: Added `map_to` function for type-aware conditional value assignment (supports string, integer, float, boolean)
  - **OML Match Expression**: Added function-based pattern matching support (`match read(field) { starts_with('prefix') => result }`)
    - String matching functions: `starts_with`, `ends_with`, `contains`, `regex_match`, `is_empty`, `iequals`
    - Numeric comparison functions: `gt`, `lt`, `eq`, `in_range`
  - **OML Parser**: Added quoted string support for `chars()` and other value constructors (single and double quotes)
  - **OML Transformer**: Added automatic temporary field filtering (fields starting with `__` are converted to ignore type)
  - **OML Syntax**: Made `pipe` keyword optional in pipe expressions (both `take(field) | func` and `pipe take(field) | func` supported)
  - **Bug Fixes**: Fixed `in_range` function parsing failure in OML match expressions
  - **Bug Fixes**: Fixed large integer precision loss in `map_to` parser
  - **Bug Fixes**: Fixed OML display output round-trip parsing compatibility

## [0.15.8] - 2026-02-03

### Changed
- Upgraded `wp-motor` core engine to v1.13.3 with the following key changes:
  - **WPL Parser**: Added support for `\t` (tab) and `\S` (non-whitespace) separators in parsing expressions
  - **WPL Parser**: Added support for quoted field names with special characters (e.g., `"field.name"`, `"field-name"`)
  - **WPL Functions**: Added `regex_match` function for regex pattern matching
  - **WPL Functions**: Added `digit_range` function for numeric range validation
  - **WPL Functions**: Added `chars_replace` function for character-level string replacement
  - **Logging Optimization**: High-frequency log paths now use `log_enabled!` guard to eliminate loop overhead when log level is filtered
  - **Bug Fixes**: Fixed compilation errors in WPL pattern parser implementations
  - **Bug Fixes**: Fixed data rescue functionality data loss issue
  - **Bug Fixes**: Removed base64 encoding from Miss Sink raw data display to show actual content
- Updated all dependencies to latest versions.
- **License Change**: Project license changed from Elastic License 2.0 to Apache 2.0.
- **Documentation**: Added CONTRIBUTING.md and updated README.md.

## [0.15.7] - 2026-01-30

### Changed
- Upgraded `wp-motor` core engine to v1.13.1 with the following key changes:
  - **WPL Parser Enhancement**: Added support for `\t` (tab) and `\S` (non-whitespace) separators in parsing expressions
  - **WPL Parser Enhancement**: Added support for quoted field names with special characters (e.g., `"field.name"`, `"field-name"`)
  - **New Function**: Added `chars_replace` function for character-level string replacement
  - **Logging Optimization**: High-frequency log paths now use `log_enabled!` guard to eliminate loop overhead when log level is filtered
  - **Removed Feature**: Removed `SO_REUSEPORT` multi-instance support from Syslog UDP Source (security risk and cross-platform inconsistency)
- Upgraded `wp-connectors` to v0.7.5-beta.

## [0.15.5] - 2026-01-28

### Changed
- Upgraded `wp-motor` core engine to v1.11.0-alpha.
- Updated project dependencies to latest versions.

## [0.15.4] - 2026-01-27

### Changed
- Updated all dependencies to latest versions for improved stability and performance.

## [0.15.3] - 2026-01-23

### Fixed
- Fixed wp-motor related issues to improve runtime stability.

## [0.15.2] - 2026-01-22

### Changed
- Migrated from `wp-engine` to `wp-motor` v1.10.2-beta:
  - wp-engine project has been renamed to wp-motor, all dependencies updated to point to new repository
  - Upgraded to v1.10.2-beta with latest runtime features and performance optimizations

## [0.15.1] - 2026-01-18

### Added
- Integrated shadow-rs for build-time information support (#100):
  - Added shadow-rs as build dependency to generate metadata at compile time
  - Version command now displays Git commit, build time, and Rust compiler version
  - Enhanced traceability for deployed binaries to facilitate troubleshooting

### Changed
- Updated project dependencies to latest versions.

## [0.15.0] - 2025-01-17

### Changed
- Upgraded `wp-engine` core engine to v1.10.0-alpha with the following key changes:
  - **New KvArr Parser**: Added key=value array format parser supporting flexible separators (comma, space, or mixed), automatic type inference, and automatic array indexing for duplicate keys
  - **Fixed Meta Fields Issue**: Fixed meta fields being ignored in sub-parser context
  - **API Improvements**: Fixed `validate_groups` function export in wp-cli-core, now exported from `wp_cli_core::utils::validate` module
- Upgraded `wp-model-core` to 0.7.1.

## [0.14.0] - 2025-01-16

### Added
- New `wproj rescue stat` command for statistics on rescue directory data:
  - Supports per-sink grouped statistics for file count, line count, and file size
  - Supports `--detail` flag to show file details
  - Supports `--json` and `--csv` output formats
- Added Doris connector support, enabling direct data writes to Apache Doris database.
- GitHub Release workflow now includes automatic CHANGELOG extraction:
  - Automatically extracts version-specific entries from CHANGELOG.md and CHANGELOG.en.md
  - English changelog shown by default, with Chinese content in collapsible section
  - Implemented via scripts/extract-changelog.sh script

### Changed
- Upgraded `wp-engine` core engine to v1.9.0-alpha.2 with the following key changes:
  - **Dynamic Speed Control Module**: Added `SpeedProfile` supporting multiple rate modes (constant, sinusoidal, stepped, burst, ramp, random walk, composite) for realistic traffic simulation
  - **Rescue Statistics Module**: New rescue data statistics functionality with per-sink grouping and multiple output formats (table, JSON, CSV)
  - **wpgen.toml Configuration Enhancement**: Support for defining `speed_profile` dynamic rate configuration in config files
  - **BlackHoleSink Enhancement**: Added `sink_sleep_ms` parameter to control delay per sink operation

### Fixed
- Fixed `speed_profile` dynamic rate configuration not taking effect in wpgen config. Now correctly reads and applies sinusoidal, stepped, burst and other dynamic rate modes from configuration files.
- Fixed compilation error caused by missing `speed_profile` field in `GenGRA` after wp-engine upgrade.
- Fixed YAML syntax error in dependabot-branch-filter workflow.
- Fixed issues related to adm.gxl configuration file.

### Documentation
- Removed outdated technical design and user guide documentation, cleaning up documentation structure.

[0.14.0]: https://github.com/wp-labs/warp-parse/releases/tag/v0.14.0

## [0.13.1] - 2026-01-14

### Changed
- Upgraded `wp-engine` core engine to v1.8.2-beta for latest runtime features and performance optimizations.
- Upgraded `wp-connectors` to v0.7.5-alpha to improve data source adapter stability.
- Enhanced CI workflows with integration testing steps based on wp-examples repository to ensure release quality.
- Cleaned up unused template files (`_gal/tpl/Cargo.toml`) and workflow configurations to simplify project structure.
- Updated README with revised performance testing documentation and examples.

[0.13.1]: https://github.com/wp-labs/warp-parse/releases/tag/v0.13.1

## [0.13.0] - 2024-05-09

> :information_source: This release follows the [wp-engine v1.8.0 changelog](https://github.com/wp-labs/wp-engine/releases/tag/v1.8.0). Changes on the CLI side primarily adapt to the core engine API updates. We recommend reading the engine release notes to understand runtime behavior differences.

### Added
- New **Field Pipe** design document (`docs/field-pipe-design.md`) explaining the execution model after splitting field collection pipes and single-field pipes, helping users understand how selectors like `take/last/@key` work with functions like `base64_decode`.
- `wproj` data, statistics, and validation subcommands now automatically load the security dictionary (`EnvDict`), providing access to secrets, variables, and other runtime configurations without manual setup.

### Changed
- Unified handling of `-q/--quiet` flags across `wproj`, `wparse`, and `wprescue` CLI tools using `wp_cli_core::split_quiet_args`, with consistent runtime feature registration for quiet mode and plugin loading.
- Migrated to `wp_cli_core` implementation for sink/source statistics and validation: `stat`/`validate` output now uses core library formatting, route/OML display aligns with the engine; `wpgen rule` direct execution also passes runtime variables to the engine layer.
- Updated dependencies in template `_gal/tpl/Cargo.toml` and main `Cargo.toml`, removing deprecated `wp-cli-utils` and directly referencing `wp-cli-core` for the latest CLI capabilities.

### Fixed
- Adapted to `wp-engine` v1.8.0 API changes where functions like `WarpProject::init/load`, `load_warp_engine_confs`, and `collect_oml_models` now require explicit `EnvDict` parameters. Resolved multiple compilation errors and improved runtime configuration consistency.
- Fixed statistics/validation commands crashing due to type mismatches with `wp-cli-core` in non-JSON mode. Now consistently converts to core library format for proper output.

[0.13.0]: https://github.com/wp-labs/warp-parse/releases/tag/v0.13.0
