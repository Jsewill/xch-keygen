use std::error::Error;

use tungstenite::Message;

use super::ssl;
use crate::chia_rpc::daemon::add_key::{Command, Response};
use crate::chia_rpc::websocket::Request;

pub fn send_add_key(req: &Request<Command>) -> Result<(), Box<dyn Error>> {
    let stream = ssl::connect("localhost", 55400)?;
    let (mut socket, _) = tungstenite::client("wss://localhost:55400/", stream)?;
    socket.send(Message::text(serde_json::to_string(req)?))?;

    loop {
        match socket.read()? {
            Message::Text(text) => return parse_add_key_response(&text),
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Close(_) => {
                return Err("Chia daemon closed the connection without a response.".into());
            }
            _ => return Err("Unexpected message from the Chia daemon.".into()),
        }
    }
}

fn parse_add_key_response(text: &str) -> Result<(), Box<dyn Error>> {
    let response: Response = serde_json::from_str(text)?;
    if !response.ack || response.command != "add_key" {
        return Err("Expected an add_key response from the Chia daemon.".into());
    }
    if !response.data.success {
        return Err(response
            .data
            .error
            .unwrap_or_else(|| "No error was provided.".to_string())
            .into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_add_key_response;
    use serde_json::json;

    #[test]
    fn reads_add_key_result_from_response_data() {
        let mut reply = json!({
            "ack": true,
            "command": "add_key",
            "request_id": "",
            "origin": "daemon",
            "destination": "xch-keygen",
            "data": {"success": true, "fingerprint": 3781984839u32}
        });
        parse_add_key_response(&reply.to_string()).unwrap();

        reply["data"] = json!({"success": false, "error": "keyring is locked"});
        let error = parse_add_key_response(&reply.to_string()).unwrap_err();
        assert_eq!(error.to_string(), "keyring is locked");

        reply["command"] = json!("ping");
        reply["data"] = json!({"success": true});
        assert!(parse_add_key_response(&reply.to_string()).is_err());
    }

    #[test]
    fn malformed_responses_return_errors() {
        for reply in ["", "not json", r#"{"success":true}"#] {
            assert!(parse_add_key_response(reply).is_err());
        }
    }
}
