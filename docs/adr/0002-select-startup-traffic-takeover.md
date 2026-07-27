---
status: accepted
---

# Select TUN or system proxy before starting the core

YIZ Edition will choose one startup traffic takeover method before creating the main window. Administrator launches select TUN directly; non-administrator launches wait for the existing service-manager Ready result for up to three seconds at 200 ms intervals. Ready selects TUN and disables system proxy, while any other outcome selects system proxy and disables TUN. The decision overwrites and persists both switches once per launch; a degraded launch does not automatically switch back to TUN if the service recovers later, and runtime service-loss behavior remains outside this decision.
