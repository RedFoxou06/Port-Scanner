import Header from "./components/Header";
import { useTheme } from "./hooks/useTheme";

export default function App() {
  const { theme, toggle } = useTheme();

  return (
    <div className="app">
      <Header theme={theme} onToggleTheme={toggle} />
    </div>
  );
}
