use exip_sys::{
    BinaryBuffer, EXIStream, IOStream, Parser, destroyParser, errorCode_EXIP_OK, initParser,
    parseHeader, serialize,
};
use std::ptr;

#[test]
fn options_header_round_trip() {
    unsafe {
        let mut bytes = [0u8; 1024];
        let buffer = BinaryBuffer {
            buf: bytes.as_mut_ptr().cast(),
            bufLen: bytes.len(),
            bufContent: 0,
            ioStrm: IOStream {
                readWriteToStream: None,
                stream: ptr::null_mut(),
            },
        };
        let mut stream: EXIStream = std::mem::zeroed();
        serialize.initHeader.unwrap()(&mut stream);
        stream.header.has_options = true;
        stream.header.opts.valueMaxLength = 17;
        stream.header.opts.valuePartitionCapacity = 8;
        assert_eq!(
            serialize.initStream.unwrap()(&mut stream, buffer, ptr::null_mut()),
            errorCode_EXIP_OK
        );
        assert_eq!(serialize.exiHeader.unwrap()(&mut stream), errorCode_EXIP_OK);
        let len = stream.context.bufferIndx + usize::from(stream.context.bitPointer != 0);
        assert_eq!(
            serialize.closeEXIStream.unwrap()(&mut stream),
            errorCode_EXIP_OK
        );

        let mut parser: Parser = std::mem::zeroed();
        let input = BinaryBuffer {
            bufContent: len,
            ..buffer
        };
        assert_eq!(
            initParser(&mut parser, input, ptr::null_mut()),
            errorCode_EXIP_OK
        );
        assert_eq!(parseHeader(&mut parser, false), errorCode_EXIP_OK);
        assert_eq!(parser.strm.header.opts.valueMaxLength, 17);
        assert_eq!(parser.strm.header.opts.valuePartitionCapacity, 8);
        destroyParser(&mut parser);
    }
}
