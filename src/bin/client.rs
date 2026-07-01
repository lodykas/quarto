use std::io::prelude::*;
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let mut stream = TcpStream::connect("91.179.100.115:2033")?;

    stream.write("Hello!".as_bytes())?;
    Ok(())
} // the stream is closed here
