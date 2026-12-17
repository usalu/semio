/// 🧵️ A funded input turn that retains a completed XML document in its original owner.
pub enum SvgFundedInputTurn { Denied, Yield(XmlTagCaptureTurn), Complete }
