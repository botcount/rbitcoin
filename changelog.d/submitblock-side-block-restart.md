Fixed

- **A side block sent to `submitblock` is kept across a restart.** The node
  used to forget it, so a longer chain built on it answered `inconclusive`
  and a node with no peers stayed on the shorter chain.
