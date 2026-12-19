use base_node::{run_node};
use serde::{Serialize, Deserialize};

struct EchoNode {
    base: base_node::BaseNode,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Payload{
    Echo { echo: String },
    EchoOk { echo: String },
    Init{
        node_id: String,
        node_ids: Vec<String>
    },
    InitOk,
}

impl EchoNode {
    fn new() -> EchoNode {
        EchoNode{
            base: base_node::BaseNode::new(),
        }
    }

}

impl base_node::Node<Payload> for EchoNode {
    fn handle_msg(&mut self, msg: base_node::Msg<Payload>) -> anyhow::Result<()> {
        match msg.body.payload {
            Payload::Echo{ref echo} => {
                let echo_ok = Payload::EchoOk{echo: echo.clone()};
                self.base.respond::<Payload>(&msg, echo_ok)
            },

            Payload::EchoOk{echo: _} => { anyhow::Ok(()) }, //ignore

            Payload::Init{ref node_id, ref node_ids} => {
                self.base.handle_init(node_id.clone(), node_ids.clone());
                
                let init_ok = Payload::InitOk;
                self.base.respond::<Payload>(&msg, init_ok)
            }
            any => { anyhow::bail!(format!("Unexpected msg type: {:?}", any)) },
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut en = EchoNode::new();
    run_node::<EchoNode, Payload>(&mut en)
}
