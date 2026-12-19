import type { ScanReport } from "../types";

interface Props {
  report: ScanReport;
}

export default function Summary({ report }: Props) {
  const stats = [
    { icon: "bi-check-circle", label: "Ouverts", value: String(report.open.length) },
    { icon: "bi-list-ul", label: "Scannés", value: String(report.scanned) },
    { icon: "bi-stopwatch", label: "Durée", value: `${(report.durationMs / 1000).toFixed(2)} s` },
    { icon: "bi-geo-alt", label: "Adresse", value: report.address },
  ];

  return (
    <div className="stats">
      {stats.map((stat) => (
        <div key={stat.label} className="card stat">
          <span className="stat-label">
            <i className={`bi ${stat.icon}`} aria-hidden="true" />
            {stat.label}
          </span>
          <span className="stat-value">{stat.value}</span>
        </div>
      ))}
    </div>
  );
}
