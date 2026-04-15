# PulseNet — Soroban DePIN IoT-to-Earn Network

**PulseNet** is a decentralized physical infrastructure network built on the
Stellar ecosystem using Soroban smart contracts. It turns real-world IoT sensor data into on-chain
micro-rewards for device owners.

This repository contains three primary components:

- A **Soroban smart contract** (Rust) for registering IoT devices and accounting for earned rewards.
- An **IoT gateway backend** (Python + FastAPI) for ingesting real-time sensor data.
- A **Next.js + TypeScript frontend** for visualizing sensor metrics and earned rewards.

---

## 1. Application Description

PulseNet allows anyone to connect physical IoT devices (such as
environmental sensors) and earn micro-rewards in tokens (e.g., USDC or XLM) for providing verified
data to the network.

At a high level:

1. IoT devices send telemetry (temperature, humidity, timestamps) to the **FastAPI gateway**.
2. The gateway validates and forwards readings to the **Soroban smart contract** running on the
   Stellar network.
3. The contract verifies the device, checks data ranges, and increments the **reward balance** of
   the device owner.
4. The **Next.js dashboard** visualizes incoming sensor data and the user's on-chain reward state.

The system is designed to be modular: the FastAPI gateway, the Soroban contract, and the Next.js
frontend can each be deployed independently, while still communicating over standard HTTP and
Soroban RPC.

---

## 2. How the System Works

PulseNet is designed as a modular 3-layer system:

1. **IoT Ingestion Layer (FastAPI)**
  - Devices send telemetry payloads (`device_id`, `temperature`, `humidity`, `timestamp`) to
    `POST /api/v1/sensor-data`.
  - The gateway validates payload structure using strict Pydantic schemas.

2. **On-Chain Logic Layer (Soroban Contract)**
  - Registered devices are mapped to owner wallet addresses.
  - The contract function `ingest_data_and_reward` validates device + data ranges.
  - A reward balance is incremented for the owner account.

3. **Visualization Layer (Next.js Dashboard)**
  - The frontend fetches data from `GET /api/v1/sensor-data`.
  - It renders live telemetry and reward-related UI for operators and device owners.

### End-to-End Data Flow

1. Sensor submits a new reading to the FastAPI gateway.
2. Gateway validates the request body and stores/returns accepted data.
3. (Production path) Gateway or an orchestrator invokes Soroban contract functions via RPC.
4. Soroban updates owner reward accounting.
5. Frontend displays current telemetry and reward state.

### Current Implementation Status

- ✅ FastAPI ingestion + listing endpoints are implemented.
- ✅ Soroban device registration and reward accounting are implemented in Rust.
- ✅ Next.js dashboard is implemented with strict TypeScript types.
- ⚠️ Token transfer execution (USDC/XLM payout) is currently represented as logical reward accounting
  and can be extended with a Soroban token contract call.

---

## 3. Core Features

- **Device Registration**
  - Register IoT devices on Soroban and associate each device with a Stellar account address.
  - Maintain a registry of active devices to control which data feeds are eligible for rewards.

- **Secure IoT Data Ingestion**
  - FastAPI endpoint `POST /api/v1/sensor-data` for ingesting metrics such as device ID,
    temperature, humidity, and timestamp.
  - Strict JSON schema validation using Pydantic models.

- **On-Chain Reward Accounting**
  - Soroban contract function `ingest_data_and_reward` validates sensor data and increments an
    internal reward balance for the device owner.
  - Reward logic is deterministic and easily auditable on-chain.

- **Next.js Dashboard**
  - Interactive dashboard that fetches IoT readings from the FastAPI gateway.
  - Displays device telemetry (temperature, humidity, timestamp) and mock earned rewards.
  - Strict TypeScript typings for all IoT data structures.

- **Wallet Awareness (Stub)**
  - A wallet panel to display a (mock) Stellar/Soroban address and associated rewards.
  - Ready to be wired into real wallet providers such as Freighter or xBull.

- **Dockerized Services**
  - Dockerfile for the FastAPI gateway for easy containerized deployment.
  - Frontend and backend are designed to run as separate containers.

---

## 4. Soroban Smart Contract (Rust / Stellar)

The Soroban contract (in `contracts/notes`) has been repurposed from a notes application into an
IoT rewards contract. It now provides functions to:

- Register devices and associate them with owner addresses.
- Ingest validated sensor readings and update an internal reward balance.
- Query accumulated reward balances for a given owner.

In a production deployment, this contract can be extended to call a Soroban token contract to
execute real micro-transfers in USDC or XLM from a rewards pool to the device owner.

### Soroban Testnet Contract ID

Current deployed contract on Soroban testnet:

- **Testnet Contract ID**: `CBGZA33ZDBIGWHW2JHTWYYYNTPXY5SZH6TEV5WP72JDQPNBH2ZANX2BJ`

---

## 5. IoT Gateway Backend (FastAPI)

Location: `iot-gateway/`

Key files:

- `app/models.py`
  - Defines a strict `SensorData` Pydantic model with fields:
    - `device_id: str`
    - `temperature: float`
    - `humidity: float`
    - `timestamp: datetime`

- `app/main.py`
  - FastAPI application exposing:
    - `GET /health` – simple health check.
    - `POST /api/v1/sensor-data` – ingest IoT sensor data, return a mock reward amount.
    - `GET /api/v1/sensor-data` – list all ingested measurements for visualization.

- `requirements.txt`
  - FastAPI, Uvicorn, and Pydantic dependencies.

- `Dockerfile`
  - Containerizes the gateway with `uvicorn app.main:app --host 0.0.0.0 --port 8000`.

Example local run (from `iot-gateway/`):

```bash
pip install -r requirements.txt
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000
```

---

## 6. Frontend Dashboard (Next.js + TypeScript)

Location: `frontend/`

The frontend is a minimal Next.js (App Router) application written in TypeScript. It focuses on a
dashboard that displays incoming IoT data and a wallet status panel.

### PulseNet UI Preview

Current dashboard preview used in this repository:

![PulseNet Dashboard Preview](./image.png)

Key elements:

- `src/types/iot.ts`
  - Strict TypeScript interfaces for `SensorReading`, `DeviceRewardSummary`, and
    `WalletRewardsSummary` to ensure typed data flows.

- `src/components/SensorTable.tsx`
  - Renders a table of sensor readings with device ID, temperature, humidity, and timestamp.

- `src/components/WalletStatus.tsx`
  - Simple wallet panel that shows a mocked Stellar address and a total rewards counter.
  - Designed to be replaced or extended with a real Stellar/Soroban wallet connector.

- `src/app/page.tsx`
  - Fetches IoT sensor readings from the FastAPI gateway
    (`http://localhost:8000/api/v1/sensor-data`) and passes them to `SensorTable`.
  - Displays contextual information about the Soroban DePIN IoT-to-Earn concept.

Example local run (from `frontend/`):

```bash
npm install
npm run dev
```

Then open `http://localhost:3000` in your browser.

---

## 7. Running the Full Stack Locally

1. **Start the IoT Gateway (FastAPI)**
   - From `iot-gateway/`:
     - Install dependencies.
     - Run `uvicorn` to start the API on port `8000`.

2. **Start the Next.js Frontend**
   - From `frontend/`:
     - Install Node.js dependencies.
     - Run `npm run dev` to start the app on port `3000`.

3. **Interact with the Soroban Contract**
   - Build and test the Rust contract from the repository root:
     - `cargo test` (requires Rust, Soroban SDK dependencies, and internet to fetch crates).
     - `cargo build --target wasm32-unknown-unknown --release` to produce the contract `.wasm`.
   - Deploy the `.wasm` to Soroban testnet using `soroban-cli` and update the Testnet Contract ID
     section above.

---

## 8. UI Screenshots

Primary preview screenshot from the repository root:

- ![PulseNet Dashboard Preview](./image.png)

Optional additional screenshots from `docs/`:

- Dashboard overview:
  - ![Dashboard Preview](./docs/screenshot1.png)

- Device detail / rewards view:
  - ![Device Rewards Detail](./docs/screenshot2.png)

---

## 9. Technology Stack & Ecosystem

- **Stellar & Soroban**
  - Stellar provides a fast, low-cost, and battle-tested blockchain network.
  - Soroban is Stellar's smart contract platform, used here to implement device registration and
    reward accounting.

- **Rust**
  - Used for Soroban contract logic, ensuring safety, performance, and predictable execution.

- **FastAPI (Python)**
  - Modern, async-first web framework ideal for high-throughput IoT ingestion.

- **Next.js + TypeScript**
  - Type-safe React framework for building modern dashboards and user interfaces.

- **Docker**
  - Provides reproducible environments for the IoT gateway and frontend services.

This project is intended as a flexible starting point for building more advanced DePIN networks on
the Soroban and Stellar ecosystem, with clear separation of concerns between IoT ingestion, smart
contract logic, and user-facing analytics.
