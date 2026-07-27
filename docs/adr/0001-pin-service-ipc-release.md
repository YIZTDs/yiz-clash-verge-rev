---
status: accepted
---

# Pin the IPC client and service bundle to one upstream release

YIZ Edition will use `clash_verge_service_ipc` version `2.3.3` from the upstream `v2.3.3` tag and bundle only the service executables from that same immutable release. The build must not resolve `latest` or an architecture rolling tag: a checked-in manifest binds the client version, release tag, archive name, and SHA-256 values, replacing stale local resources and failing the build on any mismatch.
