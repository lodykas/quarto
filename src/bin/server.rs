use std::net::{TcpListener, TcpStream};
use std::io::Read;


fn get_client(port: u16) -> TcpStream{

    let lis = TcpListener::bind(("0.0.0.0", port)).expect("can't bind");
    loop{
        match lis.accept() {
            Ok((_socket, addr)) => {
                println!("new client: {addr:?}");
                return _socket
            },
            Err(e) => println!("couldn't get client: {e:?}"),
        }
    }
}

fn main() {

    let mut remote = get_client(2033);

    let mut buf = [0; 40];
    if let Ok(n) = remote.read(&mut buf){
        let msg = std::str::from_utf8(&buf[..n]).expect("invalid utf8");
        println!("{}", &msg[..n]);
    }
}
