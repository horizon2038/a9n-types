//! Architecture-independent IRQ attributes and Port information for A9N v0.4.0.
use crate::Word;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum IrqTrigger {
    Keep = 0,
    Edge = 1,
    Level = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum IrqPolarity {
    Keep = 0,
    High = 1,
    Low = 2,
}

impl TryFrom<Word> for IrqTrigger {
    type Error = ();
    fn try_from(value: Word) -> Result<Self, ()> {
        match value {
            0 => Ok(Self::Keep),
            1 => Ok(Self::Edge),
            2 => Ok(Self::Level),
            _ => Err(()),
        }
    }
}

impl TryFrom<Word> for IrqPolarity {
    type Error = ();
    fn try_from(value: Word) -> Result<Self, ()> {
        match value {
            0 => Ok(Self::Keep),
            1 => Ok(Self::High),
            2 => Ok(Self::Low),
            _ => Err(()),
        }
    }
}

/// GET_INFO MR2..MR5: logical identity and the requested attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct InterruptInfo {
    pub input: Word,
    pub cpu: Word,
    pub trigger: IrqTrigger,
    pub polarity: IrqPolarity,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupt_attribute_values_match_the_kernel() {
        assert_eq!(IrqTrigger::try_from(0), Ok(IrqTrigger::Keep));
        assert_eq!(IrqTrigger::try_from(1), Ok(IrqTrigger::Edge));
        assert_eq!(IrqTrigger::try_from(2), Ok(IrqTrigger::Level));
        assert!(IrqTrigger::try_from(3).is_err());
        assert_eq!(IrqPolarity::try_from(0), Ok(IrqPolarity::Keep));
        assert_eq!(IrqPolarity::try_from(1), Ok(IrqPolarity::High));
        assert_eq!(IrqPolarity::try_from(2), Ok(IrqPolarity::Low));
        assert!(IrqPolarity::try_from(3).is_err());
    }

    #[test]
    fn interrupt_info_layout_matches_four_result_words() {
        let word = core::mem::size_of::<Word>();
        assert_eq!(core::mem::size_of::<InterruptInfo>(), 4 * word);
        assert_eq!(core::mem::offset_of!(InterruptInfo, input), 0);
        assert_eq!(core::mem::offset_of!(InterruptInfo, cpu), word);
        assert_eq!(core::mem::offset_of!(InterruptInfo, trigger), 2 * word);
        assert_eq!(core::mem::offset_of!(InterruptInfo, polarity), 3 * word);
    }
}
