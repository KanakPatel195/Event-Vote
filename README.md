# Event Vote

## Project Description
The Event Vote contract enables voting on events or proposals on the Stellar blockchain. It allows addresses to cast votes with their choice, creating an immutable record of voting decisions. This provides a transparent and verifiable voting system where votes cannot be altered once cast. The contract uses minimal storage to keep costs low.

This contract is perfect for organizations, communities, or groups that need to conduct transparent and verifiable voting. By storing votes on the blockchain, you create a system where voting results cannot be tampered with or disputed. Voters can verify their votes were recorded correctly, and organizers can demonstrate transparency in the voting process. This makes it ideal for organizational decisions, community proposals, event planning, or any scenario where fair and transparent voting is important.

**Key Benefits:**
- **Transparent Voting**: All votes are publicly verifiable on the blockchain
- **Immutable Records**: Votes cannot be altered once cast
- **Verifiable**: Voters can verify their votes were recorded correctly
- **Trust Building**: Transparent system builds trust in voting outcomes
- **Cost-Effective**: Low transaction costs for voting operations
- **Global Access**: Voting can be conducted from anywhere

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CAT4VTGDDJANMCR6SQ6CJW2AUPPYZAVQILLV7LYJUTEJMIVLTGJ2WASY`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CAT4VTGDDJANMCR6SQ6CJW2AUPPYZAVQILLV7LYJUTEJMIVLTGJ2WASY](https://stellar.expert/explorer/testnet/contract/CAT4VTGDDJANMCR6SQ6CJW2AUPPYZAVQILLV7LYJUTEJMIVLTGJ2WASY)

## Features
- Simple getter function to retrieve votes
- Simple setter function to cast votes
- Basic storage model using address-to-choice mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-29.wasm \
  --source-account alice \
  --network testnet \
  --alias project-29
```


