# FriendLoan

## Project Title

**FriendLoan – A Decentralized Loan Tracking Smart Contract on Stellar**

## Project Description

FriendLoan is a smart contract built on the Stellar blockchain using Soroban. It aims to solve a common problem among friends: forgetting loan details, including who borrowed money, how much they owe, and whether the debt has been repaid.

FriendLoan provides a transparent and reliable way to record and manage personal loans on the blockchain. A lender can create a loan, the borrower must confirm it, and the lender can mark it as repaid once the money has been returned.

All loan records are stored on the blockchain, allowing anyone to check loan information and calculate a borrower's outstanding debt.

## Project Vision

FriendLoan aims to make informal lending between friends more transparent, trustworthy, and easier to manage.

By using blockchain technology, the project seeks to reduce misunderstandings and disputes caused by forgotten loan agreements. It also provides a shared and verifiable record of loan information that both parties can refer to.

In the future, FriendLoan aims to develop into a more complete decentralized peer-to-peer lending management solution.

## Key Features

- **Create Loan:** The lender can create a loan by providing the borrower's address, loan amount, and repayment deadline. Each loan is assigned a unique ID automatically.
- **Borrower Confirmation:** The borrower must confirm the loan before it is considered an acknowledged debt.
- **Repayment Status:** Only the lender can mark a confirmed loan as repaid.
- **Loan Information:** Anyone can retrieve loan details using the loan ID.
- **Total Outstanding Debt:** Anyone can calculate the total outstanding debt of a borrower. Only confirmed and unpaid loans are included.
- **Access Control:** The contract requires authorization from the lender when creating or updating a loan, and from the borrower when confirming it.
- **Input Validation:** The contract prevents zero or negative loan amounts, self-lending, invalid repayment deadlines, unauthorized actions, duplicate confirmations, and duplicate repayment records.

## Usage Instructions

### 1. Prerequisites

- Rust and Cargo
- Stellar CLI
- Soroban SDK
- A Stellar Testnet account with sufficient test XLM

### 2. Build the Smart Contract

Run the following command from the project root directory:

```bash
stellar contract build
```

### 3. Deploy the Smart Contract

Deploy the compiled WASM file to Stellar Testnet:

```bash
stellar contract deploy --wasm target/wasm32v1-none/release/hello_world.wasm --source-account student --network testnet --alias my-contract
```

Save the Contract ID returned after successful deployment.

### 4. Create a Loan

The lender creates a loan by specifying the lender address, borrower address, amount, and repayment deadline.

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- create_loan --lender student --borrower borrower --amount 1000000 --due_date 1796083200
```

The contract returns a unique loan ID.

### 5. Confirm the Loan

The borrower confirms the loan using their own Stellar account:

```bash
stellar contract invoke --id my-contract --source-account borrower --network testnet -- confirm_loan --borrower borrower --loan_id 1
```

### 6. View Loan Details

Anyone can retrieve loan information using its ID:

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- get_loan --loan_id 1
```

### 7. Check Total Outstanding Debt

Retrieve the total amount of confirmed and unpaid loans belonging to a borrower:

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- total_debt --borrower borrower
```

### 8. Mark a Loan as Repaid

After receiving the repayment, the lender marks the loan as repaid:

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- mark_repaid --lender student --loan_id 1
```

**Note:** FriendLoan currently records loan information and repayment status on the blockchain. It does not automatically transfer funds or verify actual off-chain payments.

## Future Scope

The following features may be considered for future development:

- **Automatic Payment Integration:** Integrate Stellar assets such as USDC to support actual loan repayments through blockchain transactions.
- **Payment Verification:** Implement mechanisms to verify repayment transactions instead of relying solely on the lender to update the repayment status.
- **Partial Repayments:** Allow borrowers to repay loans in multiple installments and track the remaining balance.
- **Loan Cancellation:** Introduce a mechanism for handling loan cancellation before borrower confirmation.
- **Due Date Notifications:** Provide reminders for upcoming or overdue repayment deadlines.
- **User Interface:** Develop a user-friendly web application for creating, confirming, and tracking loans without requiring direct CLI interaction.
- **Improved Data Retrieval:** Optimize debt calculations and loan queries as the number of loan records increases.

## Technology Stack

- **Blockchain Network:** Stellar Testnet
- **Smart Contract Platform:** Soroban
- **Programming Language:** Rust
- **Smart Contract SDK:** soroban-sdk
- **Development Tools:** Stellar CLI
- **Build Target:** WebAssembly (WASM)
- **Data Storage:** Soroban Persistent Storage

## Contract Detail

**Contract ID:** 

**Deployer:** 

![Contract on Stellar Expert](image.png)