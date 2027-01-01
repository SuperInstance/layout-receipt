//! Hash a `pack-layout` arrange and refuse a later quantize or decode
//! that names a different layout.
//!
//! The receipt covers layout name, stream values, pad count, and slot
//! map. `origin-tile` packs one hardcoded x-then-y order. An origin-tile
//! payload labeled `RecordPad` or `FieldSplit` refuses.
//!
//! ```
//! use layout_receipt::{receipt, AdmitOp, ArrangeView, Slot, StreamView};
//!
//! let flat = ArrangeView {
//!     layout: "Flat".into(),
//!     streams: vec![StreamView {
//!         name: "Flat".into(),
//!         values: vec![1.0, 2.0],
//!         pad_count: 0,
//!         slots: vec![
//!             Slot::Field { record: 0, field: "x".into() },
//!             Slot::Field { record: 0, field: "y".into() },
//!         ],
//!     }],
//!     pad_count: 0,
//! };
//! let rec = receipt(&flat).unwrap();
//! assert!(layout_receipt::admit_later(&rec, "FieldSplit", AdmitOp::Quantize).is_err());
//! ```

#![forbid(unsafe_code)]

mod sha256;

use std::fmt;

/// One slot in a padded stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Field { record: usize, field: String },
    Pad,
}

/// One padded stream copied from a `pack-layout` arrange.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamView {
    pub name: String,
    pub values: Vec<f32>,
    pub pad_count: usize,
    pub slots: Vec<Slot>,
}

/// Arrange result copied from `pack-layout`.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeView {
    pub layout: String,
    pub streams: Vec<StreamView>,
    pub pad_count: usize,
}

/// Later operation that must name the same layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdmitOp {
    Quantize,
    Decode,
}

/// Receipt of one arrange.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutReceipt {
    pub layout: String,
    pub digest: String,
}

/// Why a receipt or later admit was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptError {
    EmptyLayout,
    UnknownLayout { name: String },
    LayoutMismatch { receipt: String, named: String },
    OriginTileLabel { label: String },
    NonFinite,
}

impl fmt::Display for ReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReceiptError::EmptyLayout => write!(f, "layout name is empty"),
            ReceiptError::UnknownLayout { name } => write!(f, "unknown layout {name}"),
            ReceiptError::LayoutMismatch { receipt, named } => {
                write!(f, "layout mismatch receipt={receipt} named={named}")
            }
            ReceiptError::OriginTileLabel { label } => {
                write!(f, "origin-tile payload labeled {label}")
            }
            ReceiptError::NonFinite => write!(f, "non-finite stream value"),
        }
    }
}

impl std::error::Error for ReceiptError {}

const KNOWN_LAYOUTS: &[&str] = &[
    "Flat",
    "RecordPad",
    "FieldSplit",
    "CellGrouped",
    "MixedFullFlat",
];

/// Canonical text of an arrange: layout name, stream values, pad count,
/// and slot map.
pub fn canonical(arrange: &ArrangeView) -> Result<String, ReceiptError> {
    let layout = canonical_layout(&arrange.layout)?;
    let mut out = format!(
        "pack-layout-v1\nlayout {layout}\npad_count {}\n",
        arrange.pad_count
    );
    out.push_str(&format!("streams {}\n", arrange.streams.len()));
    for stream in &arrange.streams {
        out.push_str(&format!(
            "stream {} pad_count {} len {}\n",
            stream.name,
            stream.pad_count,
            stream.values.len()
        ));
        for value in &stream.values {
            if !value.is_finite() {
                return Err(ReceiptError::NonFinite);
            }
            out.push_str(&format!("value {:08x}\n", value.to_bits()));
        }
        for slot in &stream.slots {
            match slot {
                Slot::Field { record, field } => {
                    out.push_str(&format!("slot field {record} {field}\n"));
                }
                Slot::Pad => out.push_str("slot pad\n"),
            }
        }
    }
    Ok(out)
}

/// Hash one arrange.
pub fn receipt(arrange: &ArrangeView) -> Result<LayoutReceipt, ReceiptError> {
    let layout = canonical_layout(&arrange.layout)?;
    let digest = sha256::sha256_hex(canonical(arrange)?.as_bytes());
    Ok(LayoutReceipt { layout, digest })
}

/// Admit a later quantize or decode only when it names the receipt layout.
pub fn admit_later(
    receipt: &LayoutReceipt,
    named_layout: &str,
    _op: AdmitOp,
) -> Result<(), ReceiptError> {
    let named = canonical_layout(named_layout)?;
    if named != receipt.layout {
        return Err(ReceiptError::LayoutMismatch {
            receipt: receipt.layout.clone(),
            named,
        });
    }
    Ok(())
}

/// An `origin-tile` payload labeled `RecordPad` or `FieldSplit` refuses.
/// `origin-tile` packs one hardcoded x-then-y order.
pub fn admit_origin_tile_label(label: &str) -> Result<(), ReceiptError> {
    let named = canonical_layout(label)?;
    if named == "RecordPad" || named == "FieldSplit" {
        return Err(ReceiptError::OriginTileLabel { label: named });
    }
    Ok(())
}

fn canonical_layout(name: &str) -> Result<String, ReceiptError> {
    if name.trim().is_empty() {
        return Err(ReceiptError::EmptyLayout);
    }
    let canonical = match name {
        "Flat" | "flat" => "Flat",
        "RecordPad" | "record_pad" | "record-pad" => "RecordPad",
        "FieldSplit" | "field_split" | "field-split" => "FieldSplit",
        "CellGrouped" | "cell_grouped" | "cell-grouped" => "CellGrouped",
        "MixedFullFlat" | "mixed_full_flat" | "mixed-full-flat" | "full_flat" => "MixedFullFlat",
        other => {
            return Err(ReceiptError::UnknownLayout {
                name: other.to_string(),
            })
        }
    };
    debug_assert!(KNOWN_LAYOUTS.contains(&canonical));
    Ok(canonical.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(name: &str, values: Vec<f32>, slots: Vec<Slot>) -> StreamView {
        StreamView {
            name: name.into(),
            pad_count: 0,
            values,
            slots,
        }
    }

    fn xy_slots() -> Vec<Slot> {
        vec![
            Slot::Field {
                record: 0,
                field: "x".into(),
            },
            Slot::Field {
                record: 0,
                field: "y".into(),
            },
            Slot::Field {
                record: 1,
                field: "x".into(),
            },
            Slot::Field {
                record: 1,
                field: "y".into(),
            },
        ]
    }

    fn flat() -> ArrangeView {
        ArrangeView {
            layout: "Flat".into(),
            streams: vec![stream("Flat", vec![1.0, 2.0, 3.0, 4.0], xy_slots())],
            pad_count: 0,
        }
    }

    fn field_split() -> ArrangeView {
        ArrangeView {
            layout: "FieldSplit".into(),
            streams: vec![
                stream(
                    "x",
                    vec![1.0, 3.0],
                    vec![
                        Slot::Field {
                            record: 0,
                            field: "x".into(),
                        },
                        Slot::Field {
                            record: 1,
                            field: "x".into(),
                        },
                    ],
                ),
                stream(
                    "y",
                    vec![2.0, 4.0],
                    vec![
                        Slot::Field {
                            record: 0,
                            field: "y".into(),
                        },
                        Slot::Field {
                            record: 1,
                            field: "y".into(),
                        },
                    ],
                ),
            ],
            pad_count: 0,
        }
    }

    #[test]
    fn empty_sha256_matches_known_digest() {
        assert_eq!(
            sha256::sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn flat_and_field_split_emit_two_receipts() {
        let left = receipt(&flat()).unwrap();
        let right = receipt(&field_split()).unwrap();
        assert_ne!(left.digest, right.digest);
        assert_eq!(left.layout, "Flat");
        assert_eq!(right.layout, "FieldSplit");
    }

    #[test]
    fn field_split_receipt_presented_as_flat_refuses() {
        let rec = receipt(&field_split()).unwrap();
        assert_eq!(
            admit_later(&rec, "Flat", AdmitOp::Quantize),
            Err(ReceiptError::LayoutMismatch {
                receipt: "FieldSplit".into(),
                named: "Flat".into(),
            })
        );
    }

    #[test]
    fn origin_tile_labeled_record_pad_or_field_split_refuses() {
        assert!(admit_origin_tile_label("RecordPad").is_err());
        assert!(admit_origin_tile_label("FieldSplit").is_err());
    }

    #[test]
    fn matching_layout_admits_decode() {
        let rec = receipt(&flat()).unwrap();
        assert_eq!(admit_later(&rec, "Flat", AdmitOp::Decode), Ok(()));
    }
}
