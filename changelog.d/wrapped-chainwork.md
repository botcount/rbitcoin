Fixed

- **A corrupted stored header no longer wraps `chainwork`.** `getblock` and
  `getblockheader` on a side-branch block, and REST `/rest/headers`, added
  header work with an unchecked `+`. A header record whose `bits` decode to
  a zero target carries all-ones work, so a release build printed a wrapped
  `chainwork` and a debug build panicked in the handler. These sums now
  saturate to all-ones, as the side-branch walk already did. Intact stores
  are unaffected (#2371).
