use serde_json::{Value, json};
#[derive(Default)]
pub struct Tasks(Vec<(String, Value)>);
impl Tasks {
    pub fn update(
        &mut self,
        id: String,
        label: String,
        progress: Option<u8>,
        done: bool,
        rate: Option<u64>,
        eta: Option<u32>,
    ) {
        self.0.retain(|(k, _)| *k != id);
        if !done && self.0.len() < 64 {
            self.0.insert(
                0,
                (
                    id,
                    json!({"name":label,"progress":progress,"rate":rate,"eta":eta}),
                ),
            )
        }
    }
    pub fn list(&self) -> Vec<&Value> {
        self.0.iter().map(|(_, v)| v).collect()
    }
}
#[test]
fn finished() {
    let mut t = Tasks::default();
    for done in [false, true] {
        t.update("a".into(), "b".into(), None, done, None, None);
        assert_eq!(t.list().is_empty(), done)
    }
}
