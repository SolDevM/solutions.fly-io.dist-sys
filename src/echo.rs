use base_node::{run_node, Init, Msg};
use serde::{Serialize, Deserialize};

struct EchoNode {
    base: base_node::BaseNode
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Payload{
    Echo { echo: String },
    EchoOk { echo: String },
}

impl EchoNode {
    fn new() -> EchoNode {
        EchoNode{
            base: base_node::BaseNode::new(),
        }
    }

}

impl base_node::Node<Payload> for EchoNode {
    fn init(&mut self, init_msg: Msg<Init>) -> anyhow::Result<()> {
        self.base.init(init_msg)
    }

    fn make_responses(
        &mut self,
        msg: base_node::Msg<Payload>,
    ) -> anyhow::Result<Option<Vec<Msg<Payload>>>> {
        let mut vec: Vec<Msg<Payload>>= Vec::new();
        match msg.body.payload {
            Payload::Echo{ref echo} => {
                let echo_ok = Payload::EchoOk{echo: echo.clone()};
                let resp = self.base.make_response_msg::<Payload>(&msg, echo_ok)?;
                vec.push(resp);
            },

            Payload::EchoOk{echo: _} => {}, // ignore
        }
        Ok(Some(vec))
    }

    fn respond(&mut self, responses: Vec<Msg<Payload>>) -> anyhow::Result<()> {
        self.base.respond(responses)
    }
}

fn main() -> anyhow::Result<()> {
    let mut en = EchoNode::new();
    run_node::<EchoNode, Payload>(&mut en)
}

#[cfg(test)]
mod tests {
    use crate::{ EchoNode, Payload };
    use base_node::{ Node, Msg, MsgBody, Init};
    use serde_json;

    #[test]
    fn test_echo() -> anyhow::Result<()> {
        let mut e = EchoNode::new();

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

        let echo_msg: Msg<Payload> =  serde_json::from_str(r#"{
                "id":0, "src":"c0", "dest":"n0",
                "body":{
                    "echo":"Please echo 62",
                    "type":"echo",
                    "msg_id":1
                }
        }"#)?;
            
        let res = e.make_responses(echo_msg);
        let Ok(Some(mut responses)) = res else {
            anyhow::bail!("No responses created for Echo msg");
        };

        let Some(echo_ok_msg) = responses.pop() else {
            anyhow::bail!("Failed to pop a response from response-list");
        };
        let Payload::EchoOk{ echo } = echo_ok_msg.body.payload else {
            anyhow::bail!("Failed to get echo response")
        };
        assert_eq!(echo, String::from("Please echo 62"));
        Ok(())
    }
}
