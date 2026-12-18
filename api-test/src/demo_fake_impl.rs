// IMPLEMENTATION file (`*_impl.rs`): a data transport written OUTSIDE psuctl, the way a user
// of the library adds one - psuctl itself is not changed. It implements psuctl's interface
// IPsuDataTransport with a simulated supply that remembers what it was set to.
use psuctl::IPsuDataTransport;

//**************************************************************
// DemoFakeTransport
//**************************************************************
/// A simulated KA3005P-compatible supply: starts at 0 V / 0 A with the output off, is always in
/// CV mode, and measures exactly what was set.
#[derive(Default)]
pub struct DemoFakeTransport {
    voltage: f32,
    current: f32,
    output_on: bool,
}

impl IPsuDataTransport for DemoFakeTransport {
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        // Commands: remember the value, answer nothing.
        if let Some(value) = command.strip_prefix("VSET1:") {
            self.voltage = value.parse()?;
            return Ok(Vec::new());
        }
        if let Some(value) = command.strip_prefix("ISET1:") {
            self.current = value.parse()?;
            return Ok(Vec::new());
        }
        // Output switch and queries: answer as the supply does.
        let answer = match command {
            "OUT1" => {
                self.output_on = true;
                Vec::new()
            }
            "OUT0" => {
                self.output_on = false;
                Vec::new()
            }
            // Flags: bit 0 = channel 1 in CV mode, bit 6 = output on.
            "STATUS?" => vec![0x01 | if self.output_on { 0x40 } else { 0x00 }],
            "VSET1?" | "VOUT1?" => format!("{:05.2}", self.voltage).into_bytes(),
            "ISET1?" | "IOUT1?" => format!("{:.3}", self.current).into_bytes(),
            "*IDN?" => b"DEMO FAKE V0.0 SN:00000000".to_vec(),
            _ => Vec::new(),
        };
        Ok(answer)
    }
}
// DemoFakeTransport END ****************************************
