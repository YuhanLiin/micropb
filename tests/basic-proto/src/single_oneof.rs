use micropb::{MessageDecode, MessageEncode, PbDecoder, PbEncoder};

mod proto {
    #![allow(clippy::all)]
    #![allow(nonstandard_style, unused, irrefutable_let_patterns)]
    include!(concat!(env!("OUT_DIR"), "/single_oneof.rs"));
}

mod proto_cached {
    #![allow(clippy::all)]
    #![allow(nonstandard_style, unused, irrefutable_let_patterns)]
    include!(concat!(env!("OUT_DIR"), "/single_oneof.cached.rs"));
}

#[test]
fn typecheck_normal_oneof() {
    let nested = proto::nested_::Nested::default();
    let _: proto::basic_::BasicTypes = nested.basic;
    let _: Option<proto::nested_::Nested_::Inner> = nested.inner;
}

#[test]
fn decode_single_oneof() {
    let mut oneof = proto::SingleOneof::default();
    assert_eq!(oneof, proto::SingleOneof::None);

    // Unknown field
    let mut decoder = PbDecoder::new([0x0A, 0x00].as_slice());
    let len = decoder.as_reader().len();
    oneof.decode(&mut decoder, len).unwrap();
    assert_eq!(oneof, proto::SingleOneof::None);

    // Decode the InnerMsg variant twice to make sure the field isn't cleared between decodes
    let mut decoder = PbDecoder::new([0x1A, 0x02, 0x08, 0x01].as_slice());
    let len = decoder.as_reader().len();
    oneof.decode(&mut decoder, len).unwrap();
    let mut decoder = PbDecoder::new([0x1A, 0x02, 0x10, 0x02].as_slice());
    let len = decoder.as_reader().len();
    oneof.decode(&mut decoder, len).unwrap();
    let proto::SingleOneof::InnerMsg(ref msg) = &oneof else {
        panic!("unexpected variant")
    };
    assert!(msg.val() == Some(&-1) && msg.val2() == Some(&1));
    #[allow(clippy::borrowed_box)] // type check
    let _: &Box<_> = msg;

    let mut decoder = PbDecoder::new([0x20, 0x00].as_slice());
    let len = decoder.as_reader().len();
    oneof.decode(&mut decoder, len).unwrap();
    assert_eq!(oneof, proto::SingleOneof::InnerEnum(0.into()));
}

#[test]
fn decode_single_oneof_wrong_wire_type() {
    let mut oneof = proto::SingleOneof::default();
    // Field 3 is a message (LEN), but this tag uses VARINT.
    let mut decoder = PbDecoder::new([0x18, 0x00].as_slice());
    let len = decoder.as_reader().len();
    assert_eq!(
        oneof.decode(&mut decoder, len),
        Err(micropb::DecodeError::WrongWireType)
    );
    assert_eq!(oneof, proto::SingleOneof::None);
}

#[test]
fn variants() {
    let oneof = proto::SingleOneof::default();
    match oneof {
        proto::SingleOneof::InnerEnum(_) => {}
        proto::SingleOneof::InnerMsg(_) => {}
        proto::SingleOneof::None => {}
    }
    // scalar variant of the oneof is skipped
}

macro_rules! encode_tests {
    ($mod:ident) => {
        #[test]
        fn encode_single_oneof() {
            let mut oneof = $mod::SingleOneof::default();
            assert_eq!(oneof.compute_size(), 0);

            oneof = $mod::SingleOneof::InnerMsg({
                let mut msg = $mod::SingleOneof_::InnerMsg::default();
                msg.set_val(-1);
                msg.set_val2(-3);
                Box::new(msg)
            });
            assert_eq!(oneof.compute_size(), 6);
            let mut encoder = PbEncoder::new(vec![]);
            oneof.encode(&mut encoder).unwrap();
            assert_eq!(encoder.into_writer(), &[0x1A, 4, 0x08, 1, 0x10, 5]);

            oneof = $mod::SingleOneof::InnerEnum(0.into());
            assert_eq!(oneof.compute_size(), 2);
            let mut encoder = PbEncoder::new(vec![]);
            oneof.encode(&mut encoder).unwrap();
            assert_eq!(encoder.into_writer(), &[0x20, 0x00]);
        }
    };
}

encode_tests!(proto);

mod cached {
    use super::*;
    encode_tests!(proto_cached);
}
