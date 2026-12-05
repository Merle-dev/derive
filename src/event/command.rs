pub enum StringOrNums {
    String(String),
    Nums(Vec<u8>),
}

impl TryInto<String> for StringOrNums {
    type Error = anyhow::Error;
    fn try_into(self) -> Result<String, Self::Error> {
        Ok(match self {
            StringOrNums::String(s) => s,
            StringOrNums::Nums(ns) => merge_nums(ns).to_string(),
        })
    }
}

impl TryInto<usize> for StringOrNums {
    type Error = anyhow::Error;
    fn try_into(self) -> Result<usize, Self::Error> {
        Ok(match self {
            StringOrNums::Nums(ns) => merge_nums(ns),
            StringOrNums::String(s) => s.parse()?,
        })
    }
}

pub struct CommandEvent {
    pub cmd: String,
    pub args: StringOrNums,
}

fn merge_nums(nums: Vec<u8>) -> usize {
    nums.into_iter()
        .enumerate()
        .rev()
        .fold(0, |a, (i, n)| a + (n as usize) * 10usize.pow(i as u32))
}
