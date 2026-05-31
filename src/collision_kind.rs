use bitflags::bitflags;

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct CollisionKind: u8 {
        #[doc = "Self collision"]
        const SELF      = 0b0001;
        const SAME_KIND = 0b0010;
        const OTHER     = 0b0100;
    }
}
