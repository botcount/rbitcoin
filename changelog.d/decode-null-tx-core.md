Fixed

- **`decoderawtransaction` and `validateaddress` print what Core prints.**
  A tx with no inputs is serialized in Core's 10-byte legacy form, without
  the segwit marker, so its `hash`, `size`, `vsize`, and `weight` match
  Core (`hash` is the txid, weight 40). `decoderawtransaction` no longer
  prints a top-level `hex`, and no verbose tx object prints `vin[].n`.
  `getrawtransaction` and `getblock` still print `hex`. `validateaddress`
  omits `isscript` for a witness v2..v16 address (#2373).
