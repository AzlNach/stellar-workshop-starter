from datetime import datetime
from pydantic import BaseModel, Field


class SensorData(BaseModel):
    """Schema for incoming IoT sensor data.

    This model is intentionally strict so the Next.js frontend and
    Soroban integration can rely on a stable, well-typed payload.
    """

    device_id: str = Field(..., description="Unique identifier of the IoT device")
    temperature: float = Field(..., description="Temperature reading in Celsius")
    humidity: float = Field(..., description="Relative humidity percentage (0-100)")
    timestamp: datetime = Field(..., description="ISO8601 timestamp when the reading was captured")
