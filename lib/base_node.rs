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
    fn init(&mut self, init_msg: Msg<Init>) -> anyhow::Result<()>;
    fn handle_msg(&mut self, msg: Msg<P>) -> anyhow::Result<()>;
}

pub struct BaseNode<'a> {
    pub id: Option<String>,
    msg_num: u64,
    peers: Vec<String>,

    pub test_out: Option<&'a mut Vec<serde_json::Value>>,
}

impl<'a> Default for BaseNode<'a> {
    fn default() -> BaseNode<'a> { BaseNode::new() }
}

impl <'a> BaseNode<'a> {
    pub fn new() -> BaseNode<'a> {
        BaseNode{
            id: None,
            msg_num: 0,
            peers: Vec::new(),
            test_out: None,
        }
    }

    pub fn init(&mut self, init_msg: Msg<Init>) -> anyhow::Result<()> {
        let Init::Init{ ref node_id, ref node_ids } = init_msg.body.payload else {
            anyhow::bail!("Invalid init message in BaseNode::init")
        };
        for id in node_ids {
            if id != node_id{
                self.peers.push(id.clone());
            }
        }
        self.id = Some(node_id.clone());

        let init_ok = Init::InitOk;
        self.respond::<Init>(&init_msg, init_ok)
    }

    pub fn set_test_out(&mut self, out: Option<&'a mut Vec<serde_json::Value>>) {
        self.test_out = out;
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

        if let Some(out) = &mut self.test_out {
            let resp_val: serde_json::Value = serde_json::to_value(&resp_msg)?;
            out.push(resp_val);
            return Ok(());
        }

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
    // Init must be the first message to the node.
    let mut init_json = String::new();
    std::io::stdin().lock().read_line(&mut init_json)?;
    // println!("Recvd init msg: {}", init_json.clone());
    let init_msg = handle_init(init_json)?;
    n.init(init_msg)?;
    
    for line_res in std::io::stdin().lock().lines() {
        let line = line_res?;
        handle_msg_str(n, line)?;
    }
    Ok(())
}

// handle_msg_str is public so that the tests for various Node
// implementations can feed in message strings to the Nodes' handle_msg().
pub fn handle_msg_str<N, P>(n: &mut N, msg_str: String) -> anyhow::Result<()>
where
    N: Node<P>,
    P: Serialize + DeserializeOwned
{
    let msg: Msg<P> = serde_json::from_str(&msg_str)?;
    n.handle_msg(msg)
}


#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Init {
    Init{
        node_id: String,
        node_ids: Vec<String>
    },
    InitOk,
}

fn handle_init(init_json: String) -> anyhow::Result<Msg<Init>> {
    let init_msg: Msg<Init> = serde_json::from_str(&init_json)?;
    match init_msg.body.payload {
        Init::Init{node_id: _, node_ids: _ } => {
            Ok(init_msg)
        },
        any => {
            anyhow::bail!(format!("Expected init msg, found {:?}", any))
        },
    }

}

#[cfg(test)]
mod tests {
    use anyhow;
    use crate::{BaseNode, Msg, Node, Init, handle_init};
    use serde::{Serialize, Deserialize};

    #[derive(Debug, Serialize, Deserialize)]
    enum TestPayload {}
    struct TestNode<'a> {
        base: BaseNode<'a>,
    }

    impl<'a> TestNode<'a> {
        fn new() -> TestNode<'a> {
            TestNode{ base: BaseNode::<'a>::new() }
        }
    }

    impl<'a> Node<TestPayload> for TestNode<'a> {
        fn init(&mut self, init_msg: Msg<Init>) -> anyhow::Result<()> {
            self.base.init(init_msg)
        }
        
        fn handle_msg(&mut self, _msg: Msg<TestPayload>) -> anyhow::Result<()> {
            anyhow::Ok(())
        }
    }

    #[test]
    fn test_init() -> anyhow::Result<()> {
        let mut node = TestNode::new();
        let init_msg =  r#"{
                "id":0, "src":"c0", "dest":"n0",
                "body":{
                    "type":"init",
                    "node_id":"n0",
                    "node_ids":["n0", "n1"],
                    "msg_id":1
                }
        }"#;

        let res = handle_init(String::from(init_msg));
        println!("failed to handle init_msg: {}, err: {:?}", init_msg, res);
        assert!(res.is_ok());
        
        let init_msg: Msg<Init> = res.unwrap();
        /*
        let _init_ok
        assert_eq!(id, String::from("n0"));
        let expected_all_ids = vec!(String::from("n0"), String::from("n1"));
        assert_eq!(all_ids, expected_all_ids);
        */

        node.init(init_msg)?;
        assert_eq!(node.base.id, Some(String::from("n0")));
        let expected_peers = vec!(String::from("n1"));
        assert_eq!(node.base.peers, expected_peers);
        Ok(())
    }

    #[test]
    fn test_bad_init() {
        let init_msg =  r#"{
                "id":0, "src":"c0", "dest":"n0",
                "body":{
                    "type":"init",
                    "node_ids":["n0", "n1"],
                    "msg_id":1
                }
        }"#;

        let res = handle_init(String::from(init_msg));
        assert!(res.is_err());
        let err = res.unwrap_err().to_string();
        assert!(err.to_string().contains(r#"missing field `node_id"#));
    }
}
