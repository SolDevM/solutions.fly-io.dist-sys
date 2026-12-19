use serde::{Serialize, Deserialize, de::DeserializeOwned};
use std::io::{BufRead, BufWriter, Write};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Msg<P> {
    pub src: String,
    pub dest: String,
    pub body: MsgBody<P>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct MsgBody<P> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_reply_to: Option<u64>,

    #[serde(flatten)]
    pub payload: P 
}

pub trait Node<P> {
    fn handle_msg(&mut self, msg: Msg<P>) -> anyhow::Result<()>;
}

pub struct BaseNode {
    pub id: Option<String>,
    msg_num: u64,
    peers: Vec<String>,
}

impl Default for BaseNode {
    fn default() -> BaseNode { BaseNode::new() }
}

impl BaseNode {
    pub fn new() -> BaseNode {
        BaseNode{
            id: None,
            msg_num: 0,
            peers: Vec::new(),
        }
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        anyhow::Ok(())
    }

    pub fn handle_init(&mut self, node_id: String, node_ids: Vec<String>) {
        self.id = Some(node_id);
        self.peers = node_ids;
    }

    pub fn respond<P>(&mut self, in_msg: &Msg<P>, payload: P) -> anyhow::Result<()> 
    where P: Serialize + std::fmt::Debug {
        // self.id must be set before any response is sent.
        let Some(self_id) = &self.id else {
            anyhow::bail!("Node's id not set yet!");
        };

        let self_id = self_id.clone();
        let msg_id = self.msg_num;
        self.msg_num += 1;

        let resp_msg = Msg {
            src: self_id,
            dest: in_msg.src.clone(),
            body: MsgBody {
                msg_id: Some(msg_id),
                in_reply_to: in_msg.body.msg_id,
                payload,
            },
        };

        let stdout = std::io::stdout().lock();
        let mut writer = BufWriter::new(stdout);
        serde_json::to_writer(&mut writer, &resp_msg)?;
        writer.write_all(b"\n")?;
        writer.flush()?;
        Ok(())
    }
}

pub fn run_node<N, P>(n: &mut N) -> anyhow::Result<()> 
where
    N: Node<P>,
    P: Serialize + DeserializeOwned
{
    for line_res in std::io::stdin().lock().lines() {
        let line = line_res?;
        let msg: Msg<P> = serde_json::from_str(&line)?;
        n.handle_msg(msg)?;
    }
    Ok(())
}
