# psuctl — architecture

How psuctl is built inside: its parts, how they talk to the power supply, and how they are tested
and shipped. For people who change psuctl. To use it, see [README.md](README.md); to build, test
and release it, see [DEVELOPMENT.md](DEVELOPMENT.md).

The diagrams are in [Mermaid](https://mermaid.js.org/) notation - flowcharts, and class and
sequence diagrams of the Unified Modeling Language (UML); GitHub draws them.

**Terms used here.** New to Rust or Python packaging? The terms of building and releasing (crate,
feature, wheel, sdist, CI, MSIX, pyo3) are explained at the top of
[DEVELOPMENT.md](DEVELOPMENT.md). For reading this file, with C or C++ in mind:

| Rust | Meaning | Like, in C / C++ |
| :-- | :-- | :-- |
| crate | what the compiler builds in one go: one library or one program (a package, the thing that is published, holds one or more) | a library or an executable |
| trait | an interface: functions a type must provide | a struct of function pointers / a pure-virtual class |
| `Box<dyn T>` | an owning pointer to some object that implements the trait `T` | `std::unique_ptr<T>` to a base class |
| `Result<X>` | either a value `X` or an error with a message (here always an `anyhow` error; `anyhow` is the error-handling library used) | a return code plus an out-parameter |
| `Option<X>` | either a value `X` (`Some(x)`) or nothing (`None`) | `std::optional<X>` / a pointer that may be null |
| `Vec<u8>` | a growable array of bytes ("bytes" in the diagrams) | `std::vector<uint8_t>` |
| `&str` | text that the caller keeps and the function only reads | `std::string_view` / `const char *` |
| `String` | text that the holder owns (compare `&str`) | `std::string` |
| `enum` | a type with a fixed set of variants; a variant can carry a value (`Command::Voltage(5.0)`) | a tagged union / `std::variant` |
| `mod name;` | "the file `name.rs` is part of this crate" | a line in the build's source list |
| `pub`, `pub(crate)`, nothing | visible to users of the library / inside the crate only / inside the file's module only | installed header / internal header / `static` |
| feature | an optional part of a crate, switched on at build time | a build option |

Three things are called "command"; this file keeps them apart: **the CLI** is the program `psuctl`
that a user types; **`Command`** is the library's type for a setting to change; a **protocol
command** is the text sent to the supply (`OUT1`).

## 1. Overview

psuctl is one Rust library, `psuctl` (`src/lib.rs`), with two front ends on top of it: the
CLI `psuctl` (command-line interface) and the Python module `psuctl`. Both only translate their
input into calls of the library; all knowledge of the supply's protocol is in the library.

```mermaid
flowchart TD
    user_cli["User in a terminal"] --> bin
    user_py["Python script"] --> pkg
    user_rs["Rust program"] --> lib
    user_rs -- "may bring" --> user_tr["a user's own data transport"]
    user_tr -. "implements" .-> port

    subgraph crate["package psuctl (crates.io)"]
        bin["program crate: CLI psuctl<br/>src/bin/psuctl.rs"]
        subgraph libcrate["library crate psuctl"]
            cli["argument model<br/>src/cli.rs (clap)"]
            lib["library<br/>src/lib.rs"]
            port["data transport interface IPsuDataTransport<br/>src/psu_data_transport/transport_ifc.rs"]
            impl["serial implementation<br/>src/psu_data_transport/serial_ka3005p_impl.rs"]
            pymod["Python binding<br/>src/py_module.rs<br/>(feature python_module)"]
            lib -- "talks to the supply only through" --> port
            lib -- "creates, through a factory function" --> impl
            impl -. "implements" .-> port
            cli -- "converts to Command of" --> lib
            pymod --> lib
        end
        bin --> cli
        bin --> lib
    end

    subgraph wheel["wheel psuctl (PyPI)"]
        pkg["package psuctl<br/>python/psuctl/__init__.py"]
        ext["native module psuctl.psuctl<br/>built from python-module/"]
        pkg --> ext
    end
    ext == "is the compiled form of" ==> pymod

    impl --> sp["serialport crate"]
    sp --> com["serial port: USB virtual COM port<br/>or RS-232 adapter, 9600 baud, 8N1"]
    com --> psu["KA3005P or compatible supply"]
```

The package psuctl holds two crates. The **library crate** is `src/lib.rs` with its parts
(`cli.rs`, `py_module.rs`, the data transport): they are compiled together and may use each
other's `pub(crate)` items. The **program crate** `src/bin/psuctl.rs` is compiled separately and
links the library from outside, as any user's program does: it sees only the `pub` items.

8N1: 8 data bits, no parity bit, 1 stop bit. In this diagram a dotted arrow means "implements the
interface". The build list, the interface-file check and the API test of the table below are
drawn in sections 2b and 6.

| Part | Path | What it does |
| :-- | :-- | :-- |
| Library | `src/lib.rs` | Types (`PowerSupply`, `Command`, `Status`, `ChannelStatus`, `Flags`, `Switch`, `Mode`, `Channel`, and the deprecated `Lock`), finding the port, the protocol (which strings to send, how to read the answers) |
| Data transport interface | `src/psu_data_transport/transport_ifc.rs` | `IPsuDataTransport`: the only way the library talks to a supply — transmit one protocol command or query, get its complete answer. Public: a user of the library can implement it (section 2a) |
| Serial implementation | `src/psu_data_transport/serial_ka3005p_impl.rs` | The data transport for a KA3005P-compatible supply on a serial port. Private to its file |
| Build list of the component | `src/psu_data_transport.rs` | Which files belong to the data transport, and what the rest of the crate may use of them (section 2b) |
| Interface-file check | `src/ifc_check.rs` | Run by the compiler: refuses a function body in an interface file (section 2b) |
| Argument model | `src/cli.rs` | The CLI's subcommands as a type of clap (the library that parses command lines), and their conversion to `Command`. Public, because the CLI is a program of its own that can use only public items of the library; hidden from the library's documentation, because only the CLI uses it |
| CLI | `src/bin/psuctl.rs` | Parses the arguments, opens the port, runs one subcommand or reads subcommands from its input (`interactive`), prints the result; adds a hint when the port may not be opened |
| Python binding | `src/py_module.rs` | The Python class `PowerSupply`, a thin wrapper over the library's `PowerSupply`, with the error type `PsuError` and the type `Mode`; written with pyo3 (the library that connects Rust and Python); compiled only with the feature `python_module` |
| Wheel crate | `python-module/` | Not published. Switches the feature on and builds the native module for the wheel, the ready-built Python package (one wheel serves Python 3.8 and later: it uses only Python's stable binary interface) |
| Python package | `python/psuctl/` | Imports the native module and exports `PowerSupply`, `PsuError` and `Mode`; `__init__.pyi` holds the type information for editors and type checkers |
| Old Python import name | `python/ka3005p/` | `from ka3005p import PowerSupply`, the import of 0.7 and of the original project: gives the same class and a `DeprecationWarning` |
| API test | `api-test/` | A separate program that uses every public item of the library, built in CI against the packaged crate and against crates.io. It brings a data transport of its own (`demo_fake_impl.rs`, a simulated supply) and runs `Command`s and queries through it |
| Drop-in test | `api-test/dropin-0.7.0/` | A program written for the original `ka3005p` 0.7.0, kept unchanged. CI builds and runs it against psuctl with only the dependency line renamed, so a removed or changed 0.7.0 item fails CI |

## 2. The library's types

```mermaid
classDiagram
    class PowerSupply {
        -transport: Box~dyn IPsuDataTransport~
        -channels: Option~list of Channel~
        +new(port_name) Result~PowerSupply~
        +new_from_serial(serial) Result~PowerSupply~
        +new_from_transport(transport) PowerSupply
        +execute(command: Command) Result
        +status() Result~Status~
        +read_output_enable() Result~bool~
        +status_report() Result~String~
        +read_channel_status(channel) Result~ChannelStatus~
        +channels() Result~list of Channel~
        +read_flags() Result~Flags~
        +read_idn() Result~String~
        +read_set_voltage() Result~f32~
        +read_set_current() Result~f32~
        +read_measured_voltage() Result~f32~
        +read_measured_current() Result~f32~
        -run_command(text) Result~bytes~
        -run_command_response(text) Result~bytes~
        -printable_ascii(bytes) String
    }
    note for PowerSupply "bytes: Vec of u8
      Result: a value, or an anyhow error
      IPsuDataTransport: section 2a"
    class Command {
        <<enumeration>>
        Power(Switch)
        Beep(Switch)
        Ovp(Switch)
        Ocp(Switch)
        Save(u32)
        Load(u32)
        Voltage(f32)
        Current(f32)
    }
    note for Command "OVP/OCP⇒Overvoltage/Overcurrent Protection"
    class Status {
        +flags: Flags
        +voltage: f32
        +current: f32
        +set_voltage: f32
        +set_current: f32
    }
    class ChannelStatus {
        +channel: Channel
        +voltage: f32
        +current: f32
        +set_voltage: f32
        +set_current: f32
        +mode: Option~Mode~
    }
    class Flags {
        -flags: u8
        +channel1: Mode
        +channel2: Mode
        +beep: Switch
        +lock: Lock
        +output: Switch
        +ocp: Switch
        +ovp: Switch
        +mode(channel) Option~Mode~
    }
    note for Flags "lock: deprecated, see section 3
      Option: a value, or None (here: output off)"
    class Switch {
        <<enumeration>>
        On
        Off
    }
    class Mode {
        <<enumeration>>
        Cc
        Cv
    }
    note for Mode "Constant Current 
                   Constant Voltage"
    class Lock {
        <<enumeration>>
        Locked
        Unlocked
    }
    class Channel {
        <<enumeration>>
        One
        Two
    }
    PowerSupply ..> Command : executes
    PowerSupply ..> Status : returns
    PowerSupply ..> ChannelStatus : returns
    ChannelStatus --> Channel
    ChannelStatus --> Mode
    Status *-- Flags
    Flags --> Mode
    Flags --> Switch
    Flags --> Lock
    Command --> Switch
```
**Notations**:
 * `+` public, `-` private;
 * `~X~` is the diagram's way to write `<X>` (`Box~dyn IPsuDataTransport~` is 
    `Box<dyn IPsuDataTransport>`);
 * `Result~X~` stands for `anyhow::Result<X>` (a bare `Result` returns nothing on success);
 * "bytes" stands for `Vec<u8>`;
 * the parameters are named; where the diagram leaves out a parameter's type, it is in the 
   list below. `IPsuDataTransport` is the subject of section 2a.
    - `PowerSupply::new(port_name: &str)` opens the serial port of that name (`COM5`, `/dev/ttyACM0`). 
    - `new_from_serial(serial: Box<dyn psuctl::serialport::SerialPort>)` takes a serial port the 
      caller opened and set up. `new_from_transport(transport: Box<dyn IPsuDataTransport>)`: section 2a.
    - The library re-exports the `serialport` crate as `psuctl::serialport`, so that a caller 
      of `new_from_serial` uses the same version of it.
    - Free functions: `list_serial_ports()` returns the ports (`Vec<serialport::SerialPortInfo>`, empty
      if there is none) whose USB vendor id - the number a USB device reports for its maker - is
      0x0416 (1046, the supply's USB chip); `find_serial_port()` opens the first of them and 
      returns     `anyhow::Result<PowerSupply>`, an error if there is none.
    - The private functions: `run_command` takes the protocol text as `&str`, passes it to the
      transport and returns the answer as it is; `run_command_response` does the same and makes an
      empty answer an error (used for queries); `printable_ascii` takes answer bytes (`Vec<u8>`) and
      turns them into text.
    - `Flags` keeps the raw status byte (`-flags`) next to the seven decoded fields.
    - `Ka3005p` is a **deprecated** alias name of `PowerSupply` (the name up to and including v0.7), kept 
       so that old code still compiles.
    - `Channel` (`One`, `Two`) names a channel: the parameter `channel` of
      `read_channel_status(channel)` and `Flags::mode(channel)` is a `Channel`, and `channels()`
      returns the channels of the supply as a read-only list (`Result<&'static [Channel]>`; a slice, the
      counterpart of a pointer to a constant array plus its length).
    - `Lock` and the field `Flags.lock` are **deprecated** (section 3 says why).
    - The private field `channels` is `None` until `channels()` has asked the supply once; then
      it holds the answer.

## 2a. The data transport interface

`PowerSupply` knows *what* to send (`VSET1:5.00`, `STATUS?`) and how to read the answers. *How* the
bytes travel and when an answer is complete is behind the interface `IPsuDataTransport`; each kind
of transport (a serial port, a network bridge, a simulated supply) is one implementation of it.
In C terms: `IPsuDataTransport` is a struct of function pointers in a header, and each
implementation fills it in its own `.c` file; in C++ a pure-virtual class.

**It is the communication line, not the power supply.** The interface abstracts only how text
gets to the supply and how the answer comes back. It knows nothing of voltage, current, output or
status:

| Question | Answered by | Behind `IPsuDataTransport`? |
| :-- | :-- | :-- |
| How do the bytes travel, and when is an answer complete? | the implementation of `IPsuDataTransport` | yes |
| Which text sets 5 V, and what does the answer to `STATUS?` mean? | `PowerSupply` (section 3) | no |
| What can a supply do (set a voltage, switch the output, report its status)? | `PowerSupply`, a concrete type | no: there is no interface for the supply itself |

So an implementation makes psuctl reach a **KA3005P-compatible** supply another way; it does not
make psuctl drive another kind of supply.

```mermaid
classDiagram 
    class PowerSupply {
        -transport: Box~dyn IPsuDataTransport~
        +new(port_name)
        +new_from_serial(serial)
        +new_from_transport(transport)
    }
    class IPsuDataTransport {
        <<interface, public>>
        +exchange(command) Result~bytes~
    }
    class SerialPsuKa3005pImpl {
        -stream: bytes in and out
        BAUD_RATE = 9600
        READ_TIMEOUT = 60 ms
    }
    class FakePsuImpl {
        -script: queue of text-answer pairs
        -sent: every text received
    }
    class DemoFakeTransport {
        -voltage, current, output
    }
    note for SerialPsuKa3005pImpl "private to serial_ka3005p_impl.rs\nmade only by its factory functions"
    note for FakePsuImpl "the stand-in of the unit tests (section 6)\nprivate to fake_impl.rs, not in any release"
    note for DemoFakeTransport "a simulated supply, outside psuctl: api-test/\nas any user's own transport"
    PowerSupply --> IPsuDataTransport : talks only through
    PowerSupply ..> SerialPsuKa3005pImpl : new() and new_from_serial() create it, through its factory functions
    IPsuDataTransport <|.. SerialPsuKa3005pImpl
    IPsuDataTransport <|.. FakePsuImpl
    IPsuDataTransport <|.. DemoFakeTransport
```

The interface, as it is declared (`src/psu_data_transport/transport_ifc.rs`):

```rust
pub trait IPsuDataTransport: Send {
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>>;
}
```

`&mut self`: the call may change the transport's state. `&str`: the protocol command as text.
`: Send` means that an implementation must be movable to another thread (true for ordinary data;
the compiler tells you if yours is not).

**The contract of `exchange`** - what `PowerSupply` relies on:

| `PowerSupply` calls it with | The implementation returns | What `PowerSupply` does with it |
| :-- | :-- | :-- |
| a protocol command that sets something (`OUT1`, `VSET1:5.00`; section 3) | `Ok` with no bytes (`Vec::new()`) | nothing: whatever bytes come back are ignored |
| a query (ends in `?`: `VOUT1?`, `STATUS?`) | `Ok` with all bytes of the answer, nothing added | parses them; no bytes at all is the error "PSU did not respond with data" (one exception: `channels()` takes no answer to `*IDN?` as "one channel", section 3) |
| either | `Err(...)` when the text could not be transmitted or the transport failed | passes the error on to its caller |

The 60 ms of section 3 belong to the serial implementation, not to the contract: a transport that
knows when an answer is complete (or that none comes) returns at once. A transport whose link
adds something around an answer (a newline at its end, a packet header) removes it: `exchange`
returns the supply's answer only.

**Writing your own** (in your own project; psuctl itself is not changed):

```rust
use psuctl::{Command, IPsuDataTransport, PowerSupply};

/// A simulated supply that remembers the voltage it was set to.
struct DemoFake {
    voltage: f32,
}

impl IPsuDataTransport for DemoFake {
    fn exchange(&mut self, command: &str) -> anyhow::Result<Vec<u8>> {
        if let Some(value) = command.strip_prefix("VSET1:") {
            self.voltage = value.parse()?;
            return Ok(Vec::new()); // sets something: no answer
        }
        match command {
            "VSET1?" => Ok(format!("{:05.2}", self.voltage).into_bytes()), // "12.50"
            _ => Ok(Vec::new()),
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut psu = PowerSupply::new_from_transport(Box::new(DemoFake { voltage: 0.0 }));
    psu.execute(Command::Voltage(12.5))?;
    assert_eq!(psu.read_set_voltage()?, 12.5);
    Ok(())
}
```

Your project needs the crates `psuctl` and `anyhow` (`cargo add psuctl anyhow`). The same example
is in the documentation of `new_from_transport`, where it is compiled and run with the tests; a
fuller simulated supply, with current, output switch and status, is `DemoFakeTransport` (the one
drawn above) in `api-test/src/demo_fake_impl.rs`.

Rust in the example: a `?` after a call returns the error to the caller at once if the call
failed, and gives the value otherwise; `Box::new(x)` moves `x` to the heap, like
`std::make_unique`; `Ok(())` is "succeeded, no value"; `if let Some(value) = …` runs its block
only if the text had that prefix, with `value` as the rest.

- **The interface is public** (`psuctl::IPsuDataTransport`, from 0.8.1 on).
- **psuctl's own implementations are hidden.** Their types are private to their files; the rest
  of the crate gets them only from factory functions that return the interface
  (`open_serial_ka3005p`, `serial_ka3005p_from_serial`, in tests `new_fake`). As an opaque
  handle in C: `Port *port_open(name)` in the header, the struct's fields only in the `.c` file.
- `PowerSupply::new(port)` and `new_from_serial(serial)` call those factories and end in
  `new_from_transport`, the one place where a `PowerSupply` gets its data transport.
- **Another supply** that speaks the same command language but sends bytes another way (another
  baud rate, answers ending in a newline, a network bridge) needs only another implementation.
  **Limit:** a supply with another command language (e.g. SCPI, Standard Commands for
  Programmable Instruments: `VOLT 5`) needs more than a transport: the protocol commands are
  part of `PowerSupply`, and psuctl has no interface at that level (see the table at the top of
  this section).
- Because the interface is public, changing it (the signature of `exchange`, a further required
  method) is a breaking change for everyone who implemented it.

## 2b. Interface files and implementation files

In `src/psu_data_transport/` the file name says what a file is, so a changed file name alone tells
whether an interface or an implementation changed:

| File name | Kind | May contain | Listed in the build list with |
| :-- | :-- | :-- | :-- |
| `*_ifc.rs` | interface | declarations only: the trait and the types its signatures need. No function body | `interface_mod!(name);` |
| `*_impl.rs` | implementation | one implementation of an interface: a private type, its factory functions, its own tests | `mod name;` |
| any other name | not bound by this rule | — | — |

```mermaid
flowchart TD
    lib["src/lib.rs<br/>PowerSupply"] --> list["src/psu_data_transport.rs<br/>build list: which files, what is exported"]
    list -- "interface_mod!" --> ifc["src/psu_data_transport/transport_ifc.rs<br/>interface"]
    list -- "mod" --> serial["src/psu_data_transport/serial_ka3005p_impl.rs<br/>implementation"]
    list -- "mod, tests only" --> fake["src/psu_data_transport/fake_impl.rs<br/>implementation"]
    serial -. "implements" .-> ifc
    fake -. "implements" .-> ifc
    check["src/ifc_check.rs<br/>declarations_only()"] -- "run by the compiler on the text of" --> ifc
```

Two things are enforced by the compiler, not by convention:

1. **An interface file holds no function body.** `interface_mod!(transport_ifc)` lists the file
   and makes the compiler run `ifc_check::declarations_only` over the file's text while it
   compiles (a `const fn`, a function the compiler itself can execute, applied to
   `include_str!`, which reads a file's text into the program at compile time). A function body in the file — a default method in the trait counts too —
   stops the build with *"interface file … holds a function body"*. The check reads text, it
   does not parse Rust: it skips comments, string and character literals, and after each `fn`
   that starts a function (not the pointer type `fn(u8)`) the next `;` or `{` decides. It
   catches the mistake; a body hidden in a macro call would pass, and a declaration with a
   `{ }` block inside its signature would be refused.
2. **Nothing outside an implementation file can use what is inside.** The implementation modules
   are private to the build list, which exports only their factory functions. A line in
   `lib.rs` that names something inside `serial_ka3005p_impl` does not compile.

**Adding an implementation** inside psuctl: a new `…_impl.rs` file, plus two lines in the build
list `src/psu_data_transport.rs` - one that lists the file, one that exports its factory function:

```rust
mod network_bridge_impl;                                   // the file belongs to the component
pub(crate) use network_bridge_impl::open_network_bridge;   // its factory, for the rest of the crate
```

The interface file and the existing implementations stay untouched. To use the new
implementation, a constructor of `PowerSupply` in `src/lib.rs` calls its factory function, as
`PowerSupply::new` calls `open_serial_ka3005p`. (Rust compiles a file only when a `mod` line lists it, as C
compiles a `.c` file only when the build lists it.) Outside psuctl, in a user's project, nothing
in psuctl changes at all.

So a change in `psu_data_transport.rs` means: the wiring changed. A change in a `*_ifc.rs` file:
an interface changed — every implementation, also users' own, is affected. A change in a
`*_impl.rs` file: only that implementation changed.

## 3. The protocol

The supply speaks plain ASCII over its serial port (one answer is not text: `STATUS?` returns one
raw byte). A **protocol command** sets something and gets
no answer; a **query** ends in `?` and gets an answer. Neither has a terminator (no newline), so
the serial implementation cannot tell from the bytes when an answer is complete: it reads until
the port has been silent for the read timeout, **60 ms**. Every call over the serial port
therefore takes at least 60 ms, a protocol command too (it waits for an answer that does not
come).

| `Command` / call | Sent | Answer |
| :-- | :-- | :-- |
| `Power(On/Off)` | `OUT1` / `OUT0` | none |
| `Beep(On/Off)` | `BEEP1` / `BEEP0` | none |
| `Ovp(On/Off)`, `Ocp(On/Off)` | `OVP1`/`OVP0`, `OCP1`/`OCP0` | none |
| `Save(n)`, `Load(n)` | `SAV<n>`, `RCL<n>`; `n` outside 1 to 5 is an error and nothing is sent | none |
| `Voltage(v)` | `VSET1:<v, 2 decimals>`, e.g. `VSET1:5.00` | none |
| `Current(i)` | `ISET1:<i, 3 decimals>`, e.g. `ISET1:1.000` | none |
| `read_measured_voltage()`, `read_measured_current()` | `VOUT1?`, `IOUT1?` | e.g. `04.99`, `0.123` |
| `read_set_voltage()`, `read_set_current()` | `VSET1?`, `ISET1?` | e.g. `05.00`, `1.000` |
| `read_flags()` | `STATUS?` | one byte of flags |
| `read_output_enable()` | `STATUS?` | bit 6 of the flags byte |
| `status()` | `STATUS?` then the four value queries above | one byte of flags, then the four values (of channel 1) |
| `read_channel_status(channel)` | `STATUS?`, then `VOUT<n>?`, `IOUT<n>?`, `VSET<n>?`, `ISET<n>?` with the channel's number `n` | one byte of flags, then the four values |
| `channels()` | `*IDN?`, once per `PowerSupply`; the result is remembered | the model name decides: two channels for a KA3305P, one for every other supply and for one that gives no answer; an error of the data transport is returned and not remembered |
| `status_report()` | what `channels()` and `status()` send; for a second channel also its four value queries | the text that `psuctl status` prints: one line per channel |
| `read_idn()` | `*IDN?` | one line of text: maker, model, firmware version, serial number |

The flags byte (bit 0 is the least significant bit, `0x01`):

| Bit | Field of `Flags` | Meaning when the bit is 1 |
| :-- | :-- | :-- |
| 0 | `channel1` | channel 1 regulates the voltage (CV); 0: the current (CC) |
| 1 | `channel2` | the same for channel 2 (a KA3005P has one channel) |
| 2, 3 | — | not decoded |
| 4 | `beep` | the beep of the panel is on |
| 5 | `ocp`, and `lock` | over-current protection is on |
| 6 | `output` | the output is on |
| 7 | `ovp` | over-voltage protection is on |

Bits 5 and 7 were measured on a KA3005P with firmware V6.1: each follows its command (`OCP1` /
`OCP0`, `OVP1` / `OVP0`) and nothing else. The older field `lock` reads the same bit 5 as "panel
locked", which is what the maker's protocol description says; on the measured supply it therefore
shows the over-current protection, not a lock. Locking that supply's panel with its LOCK key
changes no bit of the flags byte, so the lock cannot be read from it at all. For that reason
`lock` and its type `Lock` are *deprecated* since 0.8.2: they still exist, so that older code
builds, but the compiler warns whoever uses them, and the status text no longer shows them.

Bit 0 is 0 while the output is off, whatever the load: the supply regulates nothing then. So
`Flags::mode(channel)` returns `None` for "output off" and otherwise `Some(Mode::Cv)` or
`Some(Mode::Cc)`; the status text prints `OutputOFF`, `Cv` or `Cc`. Measured on the same supply
with the output on: bit 0 is 1 without a load, and 0 with a load at the current limit.

**The status text** (`status_report()`, printed by `psuctl status` and returned by Python's
`status`) has one line per channel:

```text
Voltage:  5.00 ( 5.00), Current: 0.100 (0.500), CH1: Cv, Beep: On, Output: On, OCP: Off, OVP: Off
Voltage: 11.90 (12.00), Current: 1.000 (1.000), CH2: Cc
```

The first line is a `Status` (channel 1 and the flags of the whole supply), each further line a
`ChannelStatus`; each of the two types knows how to write itself as one line of text (Rust's
`Display`, the counterpart of an `operator<<`), which is also what `println!("{}", status)`
prints. A KA3005P prints only the first. The second line was tested only with simulated
answers: the list of two-channel models (`TWO_CHANNEL_MODELS`, today the KA3305P) and the
queries `VOUT2?`, `IOUT2?`, `VSET2?`, `ISET2?` follow the maker's protocol description, and no
such supply was at hand.

A protocol command gets no acknowledgement. So `execute()` only reports whether the bytes were
written; a caller that must be sure reads the state back with `status()`.

Before an answer is parsed as a number, every byte outside printable ASCII is dropped (kept from
the original project); what is left must be a number, or the call fails.

### One query, step by step

```mermaid
sequenceDiagram
    participant C as caller
    participant P as PowerSupply
    participant I as SerialPsuKa3005pImpl
    participant S as serial port
    participant D as supply
    C->>P: read_measured_voltage()
    P->>I: exchange("VOUT1?")
    I->>S: write("VOUT1?")
    Note over I: fewer bytes written than sent: error
    S->>D: VOUT1?
    D-->>S: 04.99
    loop until a read times out (60 ms of silence)
        I->>S: read()
        S-->>I: some bytes
    end
    I-->>P: all bytes received
    P->>P: no bytes at all: error "PSU did not respond with data"
    P->>P: drop bytes outside printable ASCII, parse as f32
    P-->>C: 4.99
```

`status()` runs this five times in a row (`STATUS?`, `VOUT1?`, `IOUT1?`, `VSET1?`, `ISET1?`), so
it takes at least 0.3 s, and its values are not taken at the same instant.

## 4. The CLI

```mermaid
flowchart TD
    start["psuctl args"] --> parse["clap parses args<br/>usage error: print, exit 2<br/>--help, --version: print, exit 0"]
    parse --> isList{"list?"}
    isList -- yes --> list["print the ports, exit 0"]
    isList -- no --> open["open the port:<br/>--device, or the first one found"]
    open -- fails --> hint["error, exit 1; on 'permission denied'<br/>with a hint (dialout group)"]
    open --> which{"subcommand"}
    which -- "status, idn, measure" --> st["read from the supply, print it"]
    which -- interactive --> loop["for each line of the input:<br/>parse it as arguments,<br/>run it as one subcommand"]
    which -- other --> ex["convert to Command, execute()"]
    st --> done["exit 0<br/>(on any error: error text, exit 1)"]
    loop --> done
    ex --> done
```

Exit codes: 2 for wrong usage and 0 for `--help` / `--version`, both from clap; after that, any
error ends the CLI with exit code 1 and the error text on the error output (stderr).

One function, `run_one`, runs a single subcommand, for the plain call and for each line of
`interactive` alike: `status`, `idn` and `measure voltage|current` read from the supply and print
(`measure` prints only the number: two decimals for volts, three for amperes); every other
subcommand is one that sets something, is converted to a `Command` and executed. In `interactive`
a line with `list` or `interactive` ends it with an error.

## 5. The Python binding

The Python class `PowerSupply` holds one library `PowerSupply` and maps each method to library
calls; a library error becomes a Python `PsuError` (a class derived from `Exception`) with the
same text.

| Python | Library call |
| :-- | :-- |
| `PowerSupply(port=None)` | `PowerSupply::new(port)` or `find_serial_port()` |
| `PowerSupply.list_power_supplies()` | `list_serial_ports()`, port names only |
| `status` (read) | `status_report()` |
| `voltage`, `current` (read); `measured_voltage`, `measured_current` | `read_measured_voltage()`, `read_measured_current()` |
| `idn` (read) | `read_idn()` |
| `voltage = v`, `current = i` | `execute(Voltage(v))`, `execute(Current(i))` |
| `beep` (read / write) | `read_flags()` / `execute(Beep(..))` |
| `ocp`, `ovp` (read / write) | `read_flags()` / `execute(Ocp(..))`, `execute(Ovp(..))` |
| `enable()`, `disable()` | `execute(Power(On/Off))` |
| `is_on()`, `is_off()` | `read_flags()` |
| `mode` (read) | `read_flags()`, then `Flags::mode(Channel::One)` as the Python type `Mode` (`Mode.CC`, `Mode.CV`, `Mode.OUTPUT_OFF`) |
| `save(n)`, `load(n)` | `execute(Save(n))`, `execute(Load(n))` |
| `execute(text)` | `run_command(text)`: sends `text` as it is and returns the answer's bytes (empty for a protocol command that sets something) |

- `run_command` is not `pub`, so users of the library cannot call it; the binding may, because
  `src/py_module.rs` is a module inside `src/lib.rs` (in Rust an inner module sees the private
  items of the module that contains it).
- Reading one value is one query: `voltage`, `current`, `beep`, `idn`, `mode`, `ocp`, `ovp`,
  `measured_voltage`, `measured_current`, `is_on()` and `is_off()`
  each send a single question to the supply. Only `status` sends more: the five of `status()`, before the first of them `*IDN?` to learn
  the number of channels, and four more for a second channel.
- The class is *unsendable*: an object may be used only from the Python thread that created it
  (the serial port handle may not be shared between threads).

## 6. Tests

```mermaid
flowchart LR
    subgraph host["host, no supply (every run of CI, the automatic build and test on GitHub)"]
        ut["unit tests: src/tests.rs with the scripted fake,<br/>serial_ka3005p_impl.rs with a byte stub"]
        bt["unit tests in src/bin/psuctl.rs<br/>the permission hint; bold text only on a real terminal;<br/>subcommands on a transport of the tests' own"]
        api["api-test/<br/>every public item compiles;<br/>Commands run on its own transport;<br/>code written for 0.7.0 still builds"]
        smoke["scripts/smoke_test.py<br/>built CLI and wheel start,<br/>answer --help, fail cleanly;<br/>type stubs match the module"]
    end
    subgraph bench["bench, with a supply (before a release)"]
        hw["scripts/smoke_test.py --device PORT<br/>real settings, read back;<br/>idn, measure; save / load refuse<br/>memory 0 and 6 (no memory is written)"]
    end
```

Stand-ins replace the hardware, one per layer, as stubs do in C:

| Stand-in | Replaces | Tests | Where |
| :-- | :-- | :-- | :-- |
| scripted fake (`FakePsuImpl`) | the whole data transport (`IPsuDataTransport`) | the protocol: which protocol commands and queries `PowerSupply` sends, in which order, and how it parses the answers | `src/psu_data_transport/fake_impl.rs`, used by `src/tests.rs` |
| byte stub (`ByteStub`) | the serial port under the serial implementation | the serial implementation: the read loop joins pieces, a short write is an error | tests inside `src/psu_data_transport/serial_ka3005p_impl.rs` |
| simulated supply (`DemoFakeTransport`) | the whole data transport, from outside the crate | that a user can add a transport: `Command`s and queries through the public API | `api-test/src/demo_fake_impl.rs` |

```mermaid
classDiagram
    class IPsuDataTransport {
        <<interface>>
        +exchange(command) Result~bytes~
    }
    class FakePsuImpl {
        -script: queue of text-answer pairs
        -sent: every text received
    }
    class SerialPsuKa3005pImpl
    class ByteStub {
        max_write, max_read
        answer: bytes to hand out
        written: every byte written
    }
    class DemoFakeTransport {
        remembers voltage, current, output
    }
    IPsuDataTransport <|.. FakePsuImpl
    IPsuDataTransport <|.. SerialPsuKa3005pImpl
    IPsuDataTransport <|.. DemoFakeTransport
    SerialPsuKa3005pImpl --> ByteStub : reads and writes it in place of the serial port, in its tests
```

- The scripted fake plays a script, a list of `(expected text, answer)` pairs: a text that is not
  the next one in the script fails the test; `sent` lets the test check the order.
- `ByteStub` hands out an answer in pieces of at most `max_read` bytes, then reports a timeout —
  the end of an answer, as on the real port; `max_write` below the command's length simulates a
  port that takes only part of it. It lives in the implementation's own file, because it needs
  what is private there.
- The scripted fake and the byte stub are compiled only for `cargo test`, the command that builds
  and runs the unit tests.
- The interface-file check has unit tests of its own (`src/tests.rs`).

So the protocol code and the serial code run unchanged on the host, without a supply. What only
the bench test covers: the real timing, and how a real supply answers.

## 7. Build and delivery

```mermaid
flowchart LR
    src["source, branch dev"] --> ci["CI: checks,<br/>build + smoke test per platform"]
    ci -- "only on a tag v&lt;version&gt;" --> crate["crate psuctl<br/>crates.io"]
    ci -- "only on a tag v&lt;version&gt;" --> wheels["Python packages psuctl<br/>PyPI"]
    ci -- "on any tag" --> bins["CLI for Linux, macOS, Windows<br/>and the other release files<br/>GitHub release"]
    ci --> msix["unsigned package for the<br/>Microsoft Store (a CI artifact)"]
    msix -. "uploaded by hand" .-> store["Microsoft Store"]
    store -- "also from a terminal" --> winget["winget install<br/>--source msstore"]
```

CI builds and tests every change. Publishing needs a tag: any tag makes a GitHub release, the
tag `v<version>` on `dev` also publishes the crate and the Python packages. The Store package is
only built by CI; the maintainer uploads it. winget installs the same Store app from a
terminal; there is no separate winget package. The steps, the platforms, the approvals and the
terms are in [DEVELOPMENT.md](DEVELOPMENT.md).
