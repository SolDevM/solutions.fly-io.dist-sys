use base_node::{run_node, Init, Msg};
use serde::{Serialize, Deserialize};

struct EchoNode<'a> {
    base: base_node::BaseNode<'a>
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Payload{
    Echo { echo: String },
    EchoOk { echo: String },
}

impl<'a> EchoNode<'a> {
    fn new() -> EchoNode<'a> {
        EchoNode{
            base: base_node::BaseNode::new(),
        }
    }

}

impl<'a> base_node::Node<Payload> for EchoNode<'a> {
    fn init(&mut self, init_msg: Msg<Init>) -> anyhow::Result<()> {
        self.base.init(init_msg)
    }

    fn handle_msg(&mut self, msg: base_node::Msg<Payload>) -> anyhow::Result<()> {
        match msg.body.payload {
            Payload::Echo{ref echo} => {
                let echo_ok = Payload::EchoOk{echo: echo.clone()};
                self.base.respond::<Payload>(&msg, echo_ok)
            },

            Payload::EchoOk{echo: _} => { anyhow::Ok(()) }, // ignore
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut en = EchoNode::new();
    run_node::<EchoNode, Payload>(&mut en)
}

#[cfg(test)]
mod tests {
    use crate::{ EchoNode, Payload };
    use base_node::{ Node, Msg, MsgBody, Init, handle_msg_str };

    #[test]
    fn test_echo() -> anyhow::Result<()> {
        let mut e = EchoNode::new();
        let mut out1 = Vec::<serde_json::Value>::new();
        e.base.set_test_out(Some(&mut out1));

        e.init(Msg::<Init>{
            src: String::from("c0"),
            dest: String::from("n0"),
            body: MsgBody {
                msg_id: None,
                in_reply_to: None,
                payload: Init::Init{
                    node_id: String::from("n0"),
                    node_ids: vec!(String::from("n0")),
                },
            }
        })?;

        let echo_msg =  String::from(r#"{
                "id":0, "src":"c0", "dest":"n0",
                "body":{
                    "echo":"Please echo 62",
                    "type":"echo",
                    "msg_id":1
                }
        }"#);
            
        let mut out = Vec::<serde_json::Value>::new();
        e.base.set_test_out(Some(&mut out));

        let res = handle_msg_str(&mut e, echo_msg);
        assert!(res.is_ok());

        let echo_ok_msg = out.pop();
        assert!(echo_ok_msg.is_some());
        if let Some(echo_ok_json) = echo_ok_msg {
            let resp: Msg::<Payload> = serde_json::from_value(echo_ok_json)?;
            let Payload::EchoOk{ echo } = resp.body.payload else {
                anyhow::bail!("Failed to get echo response")
            };
            assert_eq!(echo, String::from("Please echo 62"));
        }
        Ok(())
    }
}
