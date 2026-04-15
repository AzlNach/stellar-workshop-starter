from fastapi import FastAPI
from typing import List

from .models import SensorData


app = FastAPI(
    title="Soroban DePIN IoT Gateway",
    version="0.1.0",
    description=(
        "Simple ingestion API for IoT sensor data. "
        "In a full deployment this service would validate data, "
        "forward it to Soroban smart contracts, and track rewards."
    ),
)

# In-memory storage for demo purposes only.
# In production, use a proper time-series or relational database.
SENSOR_DATA_STORE: List[SensorData] = []


@app.get("/health", tags=["health"])
async def health_check() -> dict:
    """Lightweight health endpoint for monitoring & Docker checks."""

    return {"status": "ok"}


@app.post("/api/v1/sensor-data", tags=["sensor"], response_model=dict)
async def ingest_sensor_data(payload: SensorData) -> dict:
    """Ingest a new sensor reading.

    For now we simply store the payload in memory and return a mock
    "reward" amount. Later, this endpoint can call the Soroban
    `ingest_data_and_reward` contract function via RPC.
    """

    SENSOR_DATA_STORE.append(payload)

    # Very simple mock reward calculation: 1 unit per valid reading.
    mock_reward_amount = 1.0

    return {
        "status": "accepted",
        "device_id": payload.device_id,
        "reward_amount": mock_reward_amount,
    }


@app.get("/api/v1/sensor-data", tags=["sensor"], response_model=List[SensorData])
async def list_sensor_data() -> List[SensorData]:
    """Return all ingested sensor readings.

    The Next.js dashboard can use this endpoint to render real-time
    tables or charts of device metrics.
    """

    return SENSOR_DATA_STORE
