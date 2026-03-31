#![allow(non_camel_case_types)]
#![allow(dead_code)]

use parity_scale_codec::Encode;

pub type AccountId = u16;
pub type Balance = u32;
pub type Hash = [u8; 32];

mod balances {
    use crate::*;

    #[derive(Encode)]
    pub enum Call {
        transfer { to: AccountId, amount: Balance },
        transfer_all { to: AccountId },
    }

    #[derive(Encode)]
    pub enum Error {
        InsufficientBalance,
        ExistentialDeposit,
        KeepAlive,
    }

    #[derive(Encode)]
    pub enum Event {
        Transfer {
            from: AccountId,
            to: AccountId,
            amount: Balance,
        },
    }
}

mod democracy {
    use crate::*;

    #[derive(Encode)]
    pub enum Call {
        propose { proposal_hash: Hash },
        vote { proposal_id: u32, aye: bool },
    }

    #[derive(Encode)]
    pub enum Error {
        DuplicateProposal,
    }

    #[derive(Encode)]
    pub enum Event {
        Proposed { proposal_index: Hash },
        Passed { proposal_index: Hash },
        NotPassed { proposal_index: Hash },
    }
}

mod staking {
    use crate::*;

    #[derive(Encode)]
    pub enum Call {
        unstake,
        stake {
            nominate: Vec<AccountId>,
            amount: Balance,
        },
    }

    #[derive(Encode)]
    pub enum Error {
        TooManyTargets,
        EmptyTargets,
        AlreadyBonded,
    }

    impl Into<DispatchError> for Error {
        fn into(self) -> DispatchError {
            DispatchError::Module(ModuleError {
                pallet: runtime::PalletIndex::Staking as u8,
                error: self as u8,
            })
        }
    }
}

// Similar to `sp-runtime`
mod runtime_primitives {
    use crate::*;

    #[derive(Encode)]
    pub struct ModuleError {
        pub pallet: u8,
        pub error: u8,
    }

    #[derive(Encode)]
    pub enum DispatchError {
        BadOrigin,
        Module(ModuleError),
    }
}

mod runtime {
    use crate::*;

    #[derive(Encode)]
    pub enum PalletIndex {
        Balances = 0,
        Democracy = 1,
        Staking = 2,
    }

    #[derive(Encode)]
    pub enum RuntimeCall {
        BalancesCall(balances::Call),
        DemocracyCall(democracy::Call),
        StakingCall(staking::Call),
    }

    #[derive(Encode)]
    pub enum RuntimeEvent {
        BalancesEvent(balances::Event),
        DemocracyEvent(democracy::Event),
        // No staking events... not even in the enum.
    }

    // Imagine this for all of the possible types above...
    impl Into<RuntimeEvent> for balances::Event {
        fn into(self) -> RuntimeEvent {
            RuntimeEvent::BalancesEvent(self)
        }
    }

    // Imagine this for all of the possible types above...
    impl TryFrom<RuntimeEvent> for balances::Event {
        type Error = ();

        fn try_from(outer: RuntimeEvent) -> Result<Self, ()> {
            match outer {
                RuntimeEvent::BalancesEvent(event) => Ok(event),
                _ => Err(()),
            }
        }
    }
}

use runtime_primitives::*;

fn main() {
    let democracy_call = democracy::Call::propose {
        proposal_hash: [7u8; 32],
    };
    println!("Pallet Call:   {:?}", democracy_call.encode());
    let runtime_call = runtime::RuntimeCall::DemocracyCall(democracy_call);
    println!("Runtime Call:  {:?}", runtime_call.encode());
    let staking_error = staking::Error::AlreadyBonded;
    println!("Pallet Error:  {:?}", staking_error.encode());
    let runtime_error: DispatchError = staking_error.into();
    println!("Runtime Error: {:?}", runtime_error.encode());
    let balances_event = balances::Event::Transfer {
        from: 1,
        to: 2,
        amount: 3,
    };
    println!("Pallet Event:  {:?}", balances_event.encode());
    let runtime_event: runtime::RuntimeEvent = balances_event.into();
    println!("Runtime Event: {:?}", runtime_event.encode());
}
