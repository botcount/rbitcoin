Fixed

- **`mockscheduler` takes `delta_time`, as Core names it.** The argument was
  `delta_seconds`, and `0` and values above 3600 returned `null` instead of
  an error. Out-of-range values are now the Core error.
