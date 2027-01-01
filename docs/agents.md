# layout-receipt agent contract

## Call

- `canonical(arrange) -> Result<String, ReceiptError>`
- `receipt(arrange) -> Result<LayoutReceipt, ReceiptError>`
- `admit_later(receipt, named_layout, op) -> Result<(), ReceiptError>`
- `admit_origin_tile_label(label) -> Result<(), ReceiptError>`
- `AdmitOp::Quantize` and `AdmitOp::Decode`

The caller copies a `pack-layout` arrange. This crate does not call `pack-layout`.

## Success

`Ok(LayoutReceipt)` means the arrange hashed. The digest is 64 lowercase hex digits.

`admit_later` succeeds only when the named layout matches the receipt layout.

## Failure

| Error | Meaning |
|---|---|
| `ReceiptError::EmptyLayout` | the layout name was empty |
| `ReceiptError::UnknownLayout` | the layout name was not a `pack-layout` name |
| `ReceiptError::LayoutMismatch` | a later quantize or decode named a different layout |
| `ReceiptError::OriginTileLabel` | an origin-tile payload was labeled `RecordPad` or `FieldSplit` |
| `ReceiptError::NonFinite` | a stream value was NaN or infinite |

On any error, emit no later admit.

## Invariants

- The same records arranged as `Flat` and as `FieldSplit` emit two receipts.
- A `FieldSplit` receipt presented as `Flat` refuses.
- Pad count and slot map enter the digest.
- This crate does not quantize.

## Out of scope

Calling `pack-layout`, quantize, NVFP4 kernels, origin packing, dyadic recovery, and rate claims.

## Does not prove

A matching layout receipt does not prove dyadic bit recovery.

A layout name does not prove a drift figure.

An origin-tile digest does not prove a `pack-layout` arrange.

A successful admit does not prove a rate.
