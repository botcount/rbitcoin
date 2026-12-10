Fixed

- **`decoderawtransaction` and `validateaddress` print what Core prints.**
  A tx with no inputs is serialized in Core's legacy form, without the
  segwit marker, so its `hash`, `size`, `vsize`, and `weight` match Core
  (`hash` is the txid; the null tx, with no outputs either, is 10 bytes
  and weight 40). `decoderawtransaction` no longer
  prints a top-level `hex`, and no verbose tx object prints `vin[].n`.
  `getrawtransaction` and `getblock` still print `hex`. `validateaddress`
  omits `isscript` for a witness v2..v16 address (#2373).
