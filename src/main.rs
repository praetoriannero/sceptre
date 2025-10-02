extern crate libc;
extern crate nfqueue;
use etherparse::SlicedPacket;
use is_root::is_root;
use log::info;

fn callback(msg: &nfqueue::Message, _temp: &mut ()) {
    println!("Entering callback function");
    let payload_data = msg.get_payload();
    match SlicedPacket::from_ip(&payload_data) {
        Ok(ip_pdu) => {
            println!("{:?}", ip_pdu);
            let ip_payload: Option<&etherparse::IpPayloadSlice<'_>> = ip_pdu.ip_payload();
            println!("{:?}", ip_payload);
        }
        Err(_) => (),
    };
    msg.set_verdict(nfqueue::Verdict::Accept);
}

fn main() {
    let mut q = nfqueue::Queue::new(());
    info!("Creating queue");

    if !is_root() {
        eprintln!("Not running as root user! Exiting.");
        return;
    }
    q.open();
    let mut rc = q.bind(libc::AF_INET);
    if rc == 0 {
        q.unbind(libc::AF_INET);
        info!("Unbinding queue");
    } else {
        rc = q.bind(libc::AF_INET);
        info!("Binding to queue");
    }
    assert!(rc == 0);

    q.create_queue(0, callback);
    q.set_mode(nfqueue::CopyMode::CopyPacket, 0xffff);
    q.run_loop();
    q.close();
}
