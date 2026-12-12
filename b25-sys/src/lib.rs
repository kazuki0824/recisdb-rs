use log::info;
use std::cell::Cell;
use std::io::{Error, Read, Write};
use std::sync::Mutex;

use crate::bindings::InnerDecoder;

#[cfg(feature = "block00cbc")]
mod access_control;
mod bindings;

static KEY0: Mutex<Vec<u64>> = Mutex::new(Vec::new());
static KEY1: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// Set keys so that ECM/EMM could be interpreted by StreamDecoder.
pub fn set_keys(key0: Vec<u64>, key1: Vec<u64>) {
    KEY0.lock().unwrap().clear();
    KEY0.lock().unwrap().extend(key0);
    KEY1.lock().unwrap().clear();
    KEY1.lock().unwrap().extend(key1);
}

#[cfg(all(feature = "prioritized_card_reader", not(windows)))]
fn encode_card_reader_name(name: &str) -> Option<std::ffi::CString> {
    std::ffi::CString::new(name).ok()
}

#[cfg(all(feature = "prioritized_card_reader", windows))]
fn encode_card_reader_name(name: &str) -> Option<Vec<u16>> {
    if name.contains('\0') {
        return None;
    }

    Some(name.encode_utf16().chain(std::iter::once(0)).collect())
}

/// Set the card reader name before initializing a decoder.
/// Returns false if the name is invalid or rejected by libaribb25.
#[cfg(feature = "prioritized_card_reader")]
pub fn set_card_reader_name(name: &str) -> bool {
    let name = match encode_card_reader_name(name) {
        Some(name) => name,
        None => return false,
    };

    // SAFETY: The string has the target's TCHAR representation and is NUL-terminated.
    // libaribb25 copies it into its own buffer before returning.
    unsafe { crate::bindings::override_card_reader_name_pattern(name.as_ptr()) == 0 }
}

/// Decode ARIB-STD-B25 stream with libaribb25. Both `Read` and `Write` are implemented.
pub struct StreamDecoder {
    received: Cell<usize>,
    sent: Cell<usize>,
    inner: Mutex<InnerDecoder>,
}
impl Drop for StreamDecoder {
    fn drop(&mut self) {
        info!(
            "Decoder: {}B received, and {}B converted.",
            self.received.get(),
            self.sent.get()
        );
    }
}

pub struct DecoderOptions {
    pub enable_working_key: bool,
    pub round: i32,
    pub strip: bool,
    pub emm: bool,
    pub simd: bool,
}

impl Default for DecoderOptions {
    fn default() -> Self {
        Self {
            enable_working_key: false,
            round: 4,
            strip: true,
            emm: false,
            simd: true,
        }
    }
}

impl StreamDecoder {
    pub fn new(opt: DecoderOptions) -> Result<Self, Error> {
        let inner = unsafe {
            let inner = InnerDecoder::new(opt.enable_working_key)?;
            // Set options to the decoder
            inner.dec.as_ref().set_multi2_round(opt.round);
            inner.dec.as_ref().set_strip(if opt.strip { 1 } else { 0 });
            inner.dec.as_ref().set_emm_proc(if opt.emm { 1 } else { 0 });
            inner
                .dec
                .as_ref()
                .set_simd_mode(if opt.simd { 3 } else { 0 });
            inner
        };

        Ok(Self {
            received: Cell::new(0),
            sent: Cell::new(0),
            inner: Mutex::new(inner),
        })
    }
}

impl Read for StreamDecoder {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.lock().unwrap().read(buf).map(|value| {
            self.sent.set(self.sent.get() + value);
            value
        })
    }
}

impl Write for StreamDecoder {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.lock().unwrap().write(buf).map(|value| {
            self.received.set(self.received.get() + value);
            value
        })
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.lock().unwrap().flush()
    }
}

#[cfg(all(test, feature = "prioritized_card_reader"))]
mod card_reader_tests {
    use super::{encode_card_reader_name, set_card_reader_name};

    #[test]
    fn reader_name_encoding_matches_tchar() {
        let ascii = encode_card_reader_name("ABC").unwrap();
        let unicode = encode_card_reader_name("読取機😀").unwrap();

        #[cfg(not(windows))]
        {
            assert_eq!(ascii.as_bytes_with_nul(), b"ABC\0");
            assert_eq!(unicode.as_bytes_with_nul(), "読取機😀\0".as_bytes());
        }
        #[cfg(windows)]
        {
            assert_eq!(ascii, [65, 66, 67, 0]);
            assert_eq!(unicode, [0x8aad, 0x53d6, 0x6a5f, 0xd83d, 0xde00, 0]);
        }
        assert!(encode_card_reader_name("reader\0suffix").is_none());
    }

    #[test]
    fn native_setter_accepts_valid_names_and_rejects_invalid_lengths() {
        // Keep all calls to the process-global C setter in one test.
        assert!(set_card_reader_name("Alcor Micro AU9540 03 00"));
        assert!(set_card_reader_name("読取機😀"));
        assert!(!set_card_reader_name("reader\0suffix"));
        assert!(!set_card_reader_name(""));
        assert!(set_card_reader_name(&"a".repeat(1023)));
        assert!(!set_card_reader_name(&"a".repeat(1024)));

        // The native limit counts TCHAR units, not Unicode scalar values.
        #[cfg(not(windows))]
        {
            assert!(set_card_reader_name(&"あ".repeat(341)));
            assert!(!set_card_reader_name(&"あ".repeat(342)));
        }
        #[cfg(windows)]
        {
            assert!(set_card_reader_name(&"😀".repeat(511)));
            assert!(!set_card_reader_name(&"😀".repeat(512)));
        }
    }
}
