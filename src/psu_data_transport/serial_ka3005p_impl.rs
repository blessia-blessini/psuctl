//! IMPLEMENTATION file (`*_impl.rs`) of the interface in `transport_ifc.rs`: a
//! KA3005P-compatible supply on a serial port.
//!
//! Everything here is private to this file except the two factory functions, and those return
//! the interface, not the type: no other file can use what is inside.

use super::transport_ifc::IPsuDataTransport;
use anyhow::Context;
use log::debug;
use std::io;
use std::time;

/// What [`SerialPsuKa3005pImpl`] needs from a port: bytes in and out. A serial port is one;
/// so is the byte stub in the tests below.
trait ByteStream: io::Read + io::Write + Send {}
impl<T: io::Read + io::Write + Send> ByteStream for T {}

//**************************************************************
// SerialPsuKa3005pImpl
//**************************************************************
/// [`IPsuDataTransport`] for a KA3005P-compatible supply on a serial port: 9600 baud, 8N1.
/// The supply ends neither commands nor answers with a terminator, so an answer is complete
/// when the port has been silent for [`READ_TIMEOUT`].
struct SerialPsuKa3005pImpl {
    stream: Box<dyn ByteStream>,
}

const BAUD_RATE: u32 = 9600;
const READ_TIMEOUT: time::Duration = time::Duration::from_millis(60);

impl IPsuDataTransport for SerialPsuKa3005pImpl {
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        let bytes = command.as_bytes();
        debug!("Sending command: {}", command);
        if self.stream.write(bytes)? != bytes.len() {
            return Err(anyhow::anyhow!("Could not write command"));
        }
        self.stream.flush()?;
        let mut result: Vec<u8> = Vec::new();
        let mut is_done = false;
        while !is_done {
            let mut serial_buf: Vec<u8> = vec![0; 512];
            match self.stream.read(serial_buf.as_mut_slice()) {
                Ok(count) => {
                    result.extend(serial_buf.drain(..count));
                }
                Err(ref e) if e.kind() == io::ErrorKind::TimedOut => {
                    is_done = true;
                }
                Err(e) => {
                    return Err(e).with_context(|| "could not retrieve response from power supply")
                }
            };
        }
        debug!(
            "Received response, raw: {:?}, as string: {})",
            result,
            String::from_utf8_lossy(&result)
        );
        Ok(result)
    }
}
// SerialPsuKa3005pImpl END ************************************

//**************************************************************
// open_serial_ka3005p
//**************************************************************
/// Factory: open the serial port `port_name` with the supply's settings.
pub(crate) fn open_serial_ka3005p(port_name: &str) -> anyhow::Result<Box<dyn IPsuDataTransport>> {
    let serial = serialport::new(port_name, BAUD_RATE)
        .timeout(READ_TIMEOUT)
        .parity(serialport::Parity::None)
        .stop_bits(serialport::StopBits::One)
        .open()?;
    Ok(Box::new(from_stream(Box::new(serial))))
}
// open_serial_ka3005p END *************************************

//**************************************************************
// serial_ka3005p_from_serial
//**************************************************************
/// Factory: use a serial port the caller opened; its read timeout ends each answer.
pub(crate) fn serial_ka3005p_from_serial(
    serial: Box<dyn serialport::SerialPort>,
) -> Box<dyn IPsuDataTransport> {
    Box::new(from_stream(Box::new(serial)))
}
// serial_ka3005p_from_serial END ******************************

/// The one place where the implementation gets its byte stream (a port, or the test stub).
fn from_stream(stream: Box<dyn ByteStream>) -> SerialPsuKa3005pImpl {
    SerialPsuKa3005pImpl { stream }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    //**************************************************************
    // ByteStub
    //**************************************************************
    /// Byte-level stand-in for a serial port: write() takes at most `max_write` bytes and
    /// records them; read() hands out `answer` in pieces of at most `max_read` bytes, then
    /// times out (the end of an answer).
    struct ByteStub {
        max_write: usize,
        max_read: usize,
        answer: VecDeque<u8>,
        written: Arc<Mutex<Vec<u8>>>,
    }

    impl io::Write for ByteStub {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let n = buf.len().min(self.max_write);
            self.written.lock().unwrap().extend_from_slice(&buf[..n]);
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl io::Read for ByteStub {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.answer.len().min(self.max_read).min(buf.len());
            if n == 0 {
                return Err(io::ErrorKind::TimedOut.into());
            }
            for (slot, byte) in buf.iter_mut().zip(self.answer.drain(..n)) {
                *slot = byte;
            }
            Ok(n)
        }
    }

    /// The implementation on a [`ByteStub`]; returns it and the bytes written.
    fn on_stub(
        max_write: usize,
        max_read: usize,
        answer: &[u8],
    ) -> (SerialPsuKa3005pImpl, Arc<Mutex<Vec<u8>>>) {
        let written = Arc::new(Mutex::new(Vec::new()));
        let stub = ByteStub {
            max_write,
            max_read,
            answer: answer.iter().copied().collect(),
            written: written.clone(),
        };
        (from_stream(Box::new(stub)), written)
    }
    // ByteStub END ************************************************

    #[test]
    fn test_short_write_is_an_error() {
        // A port that takes only 2 bytes of "VSET1:5.00": error, and the rest is not sent later.
        let (mut transport, written) = on_stub(2, usize::MAX, b"");
        assert!(transport.exchange("VSET1:5.00").is_err());
        assert_eq!(written.lock().unwrap().as_slice(), b"VS");
    }

    #[test]
    fn test_port_accepting_nothing_is_an_error() {
        let (mut transport, written) = on_stub(0, usize::MAX, b"");
        assert!(transport.exchange("VSET1:5.00").is_err());
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn test_answer_in_one_byte_pieces_is_joined() {
        // The read loop collects pieces until the timeout.
        let (mut transport, written) = on_stub(usize::MAX, 1, b"12.34");
        assert_eq!(transport.exchange("VOUT1?").unwrap(), b"12.34");
        assert_eq!(written.lock().unwrap().as_slice(), b"VOUT1?");
    }

    #[test]
    fn test_command_without_answer_returns_no_bytes() {
        let (mut transport, written) = on_stub(usize::MAX, usize::MAX, b"");
        assert!(transport.exchange("OUT0").unwrap().is_empty());
        assert_eq!(written.lock().unwrap().as_slice(), b"OUT0");
    }
}
