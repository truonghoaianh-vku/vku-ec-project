
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    Address, Env,
};

// Các lỗi có thể xảy ra trong FriendLoan.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    SelfLoan = 2,
    InvalidDueDate = 3,
    LoanNotFound = 4,
    NotBorrower = 5,
    NotLender = 6,
    AlreadyConfirmed = 7,
    NotConfirmed = 8,
    AlreadyRepaid = 9,
    CounterOverflow = 10,
    DebtOverflow = 11,
}

// Cấu trúc lưu thông tin một khoản vay.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Loan {
    pub id: u64,
    pub lender: Address,
    pub borrower: Address,
    pub amount: i128,
    pub due_date: u64,
    pub confirmed: bool,
    pub repaid: bool,
}

// Các khóa dùng để lưu dữ liệu trên blockchain.
#[contracttype]
pub enum DataKey {
    Counter,
    Loan(u64),
}

#[contract]
pub struct FriendLoan;

#[contractimpl]
impl FriendLoan {

    // Người cho vay tạo một khoản vay mới.
    pub fn create_loan(
        env: Env,
        lender: Address,
        borrower: Address,
        amount: i128,
        due_date: u64,
    ) -> Result<u64, Error> {
        lender.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        if lender == borrower {
            return Err(Error::SelfLoan);
        }

        if due_date <= env.ledger().timestamp() {
            return Err(Error::InvalidDueDate);
        }

        let storage = env.storage().persistent();

        let counter: u64 = match storage.get(&DataKey::Counter) {
            Some(value) => value,
            None => 0,
        };

        let loan_id = counter
            .checked_add(1)
            .ok_or(Error::CounterOverflow)?;

        let loan = Loan {
            id: loan_id,
            lender,
            borrower,
            amount,
            due_date,
            confirmed: false,
            repaid: false,
        };

        storage.set(&DataKey::Loan(loan_id), &loan);
        storage.set(&DataKey::Counter, &loan_id);

        Ok(loan_id)
    }

    // Người vay xác nhận khoản vay.
    pub fn confirm_loan(
        env: Env,
        borrower: Address,
        loan_id: u64,
    ) -> Result<(), Error> {
        borrower.require_auth();

        let storage = env.storage().persistent();

        let mut loan: Loan = match storage.get(&DataKey::Loan(loan_id)) {
            Some(value) => value,
            None => return Err(Error::LoanNotFound),
        };

        if loan.borrower != borrower {
            return Err(Error::NotBorrower);
        }

        if loan.confirmed {
            return Err(Error::AlreadyConfirmed);
        }

        loan.confirmed = true;

        storage.set(&DataKey::Loan(loan_id), &loan);

        Ok(())
    }

    // Người cho vay đánh dấu khoản vay đã được hoàn trả.
    pub fn mark_repaid(
        env: Env,
        lender: Address,
        loan_id: u64,
    ) -> Result<(), Error> {
        lender.require_auth();

        let storage = env.storage().persistent();

        let mut loan: Loan = match storage.get(&DataKey::Loan(loan_id)) {
            Some(value) => value,
            None => return Err(Error::LoanNotFound),
        };

        if loan.lender != lender {
            return Err(Error::NotLender);
        }

        if !loan.confirmed {
            return Err(Error::NotConfirmed);
        }

        if loan.repaid {
            return Err(Error::AlreadyRepaid);
        }

        loan.repaid = true;

        storage.set(&DataKey::Loan(loan_id), &loan);

        Ok(())
    }

    // Bất kỳ ai cũng có thể xem thông tin khoản vay theo mã.
    pub fn get_loan(
        env: Env,
        loan_id: u64,
    ) -> Result<Loan, Error> {
        let storage = env.storage().persistent();

        let loan: Loan = match storage.get(&DataKey::Loan(loan_id)) {
            Some(value) => value,
            None => return Err(Error::LoanNotFound),
        };

        Ok(loan)
    }

    // Tính tổng số tiền một người đang nợ từ các khoản vay đã xác nhận và chưa trả.
    pub fn total_debt(
        env: Env,
        borrower: Address,
    ) -> Result<i128, Error> {
        let storage = env.storage().persistent();

        let counter: u64 = match storage.get(&DataKey::Counter) {
            Some(value) => value,
            None => return Ok(0),
        };

        let mut total: i128 = 0;
        let mut loan_id: u64 = 1;

        while loan_id <= counter {
            let loan: Loan = match storage.get(&DataKey::Loan(loan_id)) {
                Some(value) => value,
                None => return Err(Error::LoanNotFound),
            };

            if loan.borrower == borrower
                && loan.confirmed
                && !loan.repaid
            {
                total = total
                    .checked_add(loan.amount)
                    .ok_or(Error::DebtOverflow)?;
            }

            if loan_id == counter {
                break;
            }

            loan_id += 1;
        }

        Ok(total)
    }
}
