Fixed

- **`mockscheduler` takes `delta_time`, as Core names it.** The argument was
  `delta_seconds`, and values outside 1 to 3600 returned `null`. They are now
  the Core error.
