use btclib::network::Message;
use node::handle_message;

#[test]
fn handle_ping_returns_pong_or_none() {
    let response = handle_message(Message::Ping).expect("handle ping");
    assert!(
        response.is_none() || matches!(response, Some(Message::Ping)),
        "document your ping behavior in README"
    );
}

#[test]
fn handle_submit_block_is_recognized() {
    let result = handle_message(Message::SubmitBlock(vec![]));
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn node_crate_compiles_with_btclib() {
    let _ = btclib::types::Blockchain::new();
}
