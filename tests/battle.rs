use layout_receipt::{
    admit_later, admit_origin_tile_label, receipt, AdmitOp, ArrangeView, ReceiptError, Slot,
    StreamView,
};

fn field(record: usize, name: &str) -> Slot {
    Slot::Field {
        record,
        field: name.into(),
    }
}

fn flat_arrange() -> ArrangeView {
    ArrangeView {
        layout: "Flat".into(),
        streams: vec![StreamView {
            name: "Flat".into(),
            values: vec![1.0, 2.0, 3.0, 4.0],
            pad_count: 12,
            slots: vec![
                field(0, "x"),
                field(0, "y"),
                field(1, "x"),
                field(1, "y"),
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
                Slot::Pad,
            ],
        }],
        pad_count: 12,
    }
}

fn field_split_arrange() -> ArrangeView {
    ArrangeView {
        layout: "FieldSplit".into(),
        streams: vec![
            StreamView {
                name: "x".into(),
                values: vec![1.0, 3.0],
                pad_count: 0,
                slots: vec![field(0, "x"), field(1, "x")],
            },
            StreamView {
                name: "y".into(),
                values: vec![2.0, 4.0],
                pad_count: 0,
                slots: vec![field(0, "y"), field(1, "y")],
            },
        ],
        pad_count: 0,
    }
}

/// First falsifier: the same records arranged as `Flat` and as `FieldSplit`
/// emit two receipts.
#[test]
fn same_records_as_flat_and_field_split_emit_two_receipts() {
    let flat = receipt(&flat_arrange()).unwrap();
    let split = receipt(&field_split_arrange()).unwrap();
    assert_ne!(flat.digest, split.digest);
    assert_eq!(flat.layout, "Flat");
    assert_eq!(split.layout, "FieldSplit");
}

/// A `FieldSplit` receipt presented as `Flat` refuses.
#[test]
fn field_split_receipt_presented_as_flat_refuses() {
    let split = receipt(&field_split_arrange()).unwrap();
    assert_eq!(
        admit_later(&split, "Flat", AdmitOp::Quantize),
        Err(ReceiptError::LayoutMismatch {
            receipt: "FieldSplit".into(),
            named: "Flat".into(),
        })
    );
    assert!(admit_later(&split, "Flat", AdmitOp::Decode).is_err());
}

/// An `origin-tile` payload labeled `RecordPad` or `FieldSplit` refuses.
#[test]
fn origin_tile_payload_labeled_record_pad_or_field_split_refuses() {
    assert_eq!(
        admit_origin_tile_label("RecordPad"),
        Err(ReceiptError::OriginTileLabel {
            label: "RecordPad".into(),
        })
    );
    assert_eq!(
        admit_origin_tile_label("FieldSplit"),
        Err(ReceiptError::OriginTileLabel {
            label: "FieldSplit".into(),
        })
    );
}

#[test]
fn matching_flat_quantize_admits() {
    let flat = receipt(&flat_arrange()).unwrap();
    assert_eq!(admit_later(&flat, "flat", AdmitOp::Quantize), Ok(()));
}

#[test]
fn pad_count_enters_the_digest() {
    let mut other = flat_arrange();
    other.pad_count = 0;
    other.streams[0].pad_count = 0;
    assert_ne!(
        receipt(&flat_arrange()).unwrap().digest,
        receipt(&other).unwrap().digest
    );
}

#[test]
fn slot_map_enters_the_digest() {
    let mut other = flat_arrange();
    other.streams[0].slots[0] = field(0, "y");
    assert_ne!(
        receipt(&flat_arrange()).unwrap().digest,
        receipt(&other).unwrap().digest
    );
}

#[test]
fn unknown_layout_refuses() {
    let mut arrange = flat_arrange();
    arrange.layout = "sideways".into();
    assert!(matches!(
        receipt(&arrange),
        Err(ReceiptError::UnknownLayout { .. })
    ));
}

#[test]
fn non_finite_value_refuses() {
    let mut arrange = flat_arrange();
    arrange.streams[0].values[0] = f32::NAN;
    assert_eq!(receipt(&arrange), Err(ReceiptError::NonFinite));
}

#[test]
fn digest_is_64_lowercase_hex() {
    let rec = receipt(&flat_arrange()).unwrap();
    assert_eq!(rec.digest.len(), 64);
    assert!(rec
        .digest
        .bytes()
        .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
}
