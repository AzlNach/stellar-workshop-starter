import { SensorTable } from "@/components/SensorTable";
import { WalletStatus } from "@/components/WalletStatus";
import type { SensorReading } from "@/types/iot";

async function fetchSensorData(): Promise<SensorReading[]> {
  // NOTE: For local development we assume the FastAPI gateway is running
  // on http://localhost:8000. In production this should be configured via
  // environment variables.
  try {
    const res = await fetch("http://localhost:8000/api/v1/sensor-data", {
      // Disable Next.js caching so the dashboard feels more "live".
      cache: "no-store",
    });

    if (!res.ok) {
      console.error("Failed to fetch sensor data", res.status);
      return [];
    }

    const json = await res.json();

    // Map backend keys (snake_case) to frontend camelCase.
    return (json as any[]).map((item) => ({
      deviceId: item.device_id,
      temperature: item.temperature,
      humidity: item.humidity,
      timestamp: item.timestamp,
    } satisfies SensorReading));
  } catch (err) {
    console.error("Error fetching sensor data", err);
    return [];
  }
}

export default async function Page() {
  const readings = await fetchSensorData();
  const avgTemp = readings.length
    ? readings.reduce((acc, item) => acc + item.temperature, 0) / readings.length
    : 0;
  const avgHumidity = readings.length
    ? readings.reduce((acc, item) => acc + item.humidity, 0) / readings.length
    : 0;

  return (
    <div className="dashboard-stack">
      <header className="hero-card">
        <div>
          <p className="brand-kicker">PulseNet</p>
          <h1 className="hero-title">Minimal DePIN Control Surface</h1>
        </div>
        <p className="hero-subtitle">
          Elegant real-time monitoring for IoT telemetry and reward activity on
          Soroban within the Stellar ecosystem.
        </p>

        <div className="metrics-row">
          <article className="metric-tile">
            <p className="metric-label">Total Readings</p>
            <p className="metric-value">{readings.length}</p>
          </article>
          <article className="metric-tile">
            <p className="metric-label">Avg Temperature</p>
            <p className="metric-value">{avgTemp.toFixed(1)}°C</p>
          </article>
          <article className="metric-tile">
            <p className="metric-label">Avg Humidity</p>
            <p className="metric-value">{avgHumidity.toFixed(1)}%</p>
          </article>
        </div>
      </header>

      <div className="content-grid">
        <section className="panel">
          <h2 className="panel-title">Live Sensor Stream</h2>
          <SensorTable readings={readings} />
        </section>

        <WalletStatus rewardsSummary={readings.length} />
      </div>
    </div>
  );
}
