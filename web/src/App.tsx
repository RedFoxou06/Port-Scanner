import { useState } from "react";
import { scan } from "./api";
import ErrorMessage from "./components/ErrorMessage";
import Header from "./components/Header";
import ResultsTable from "./components/ResultsTable";
import ScanForm from "./components/ScanForm";
import Summary from "./components/Summary";
import { useTheme } from "./hooks/useTheme";
import type { ScanReport, ScanRequest } from "./types";

export default function App() {
  const { theme, toggle } = useTheme();
  const [running, setRunning] = useState(false);
  const [report, setReport] = useState<ScanReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (request: ScanRequest) => {
    setRunning(true);
    setError(null);
    try {
      setReport(await scan(request));
    } catch (e) {
      setReport(null);
      setError(String(e));
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="app">
      <Header theme={theme} onToggleTheme={toggle} />
      <main>
        <ScanForm running={running} onSubmit={handleSubmit} />
        {error && <ErrorMessage message={error} />}
        {report && (
          <>
            <Summary report={report} />
            <ResultsTable report={report} />
          </>
        )}
      </main>
    </div>
  );
}
