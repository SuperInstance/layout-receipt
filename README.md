# layout-receipt

`layout-receipt` hashes a `pack-layout` arrange: layout name, stream values, pad count, and slot map. A later quantize or decode that names a different layout refuses.

`pack-layout` has no digest. `origin-tile` packs one hardcoded x-then-y order. An `origin-tile` payload labeled `RecordPad` or `FieldSplit` refuses.

This is an independent crate. The library has no dependencies.

## Install

The library name is `layout_receipt`.

```rust
use layout_receipt::{admit_later, receipt, AdmitOp, ArrangeView, Slot, StreamView};

let arrange = ArrangeView {
    layout: "Flat".into(),
    streams: vec![StreamView {
        name: "Flat".into(),
        values: vec![1.0, 2.0],
        pad_count: 0,
        slots: vec![
            Slot::Field { record: 0, field: "x".into() },
            Slot::Field { record: 0, field: "y".into() },
        ],
    }],
    pad_count: 0,
};
let rec = receipt(&arrange).unwrap();
assert!(admit_later(&rec, "FieldSplit", AdmitOp::Decode).is_err());
```

## Level 1 — hash the arrange

The digest covers layout name, stream values, pad count, and slot map.

## Level 2 — two layouts, two receipts

The same records arranged as `Flat` and as `FieldSplit` emit two receipts.

## Level 3 — later name must match

A `FieldSplit` receipt presented as `Flat` refuses. An `origin-tile` payload labeled `RecordPad` or `FieldSplit` refuses.

## Level 4 — what a matching receipt does not prove

A matching layout name does not prove dyadic recovery. A layout name is not a drift figure.

## For agents

1. Copy the `pack-layout` arrange into `ArrangeView`.
2. Store `receipt`.
3. On a later quantize or decode, name the same layout.
4. Do not label an `origin-tile` payload `RecordPad` or `FieldSplit`.
5. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
