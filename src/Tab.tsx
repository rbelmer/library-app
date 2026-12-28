import { useState } from "react";
import leafLogo from "./assets/logo.svg";
import "./Tab.css";

const TABS = [
    { id: "accueil", label: "Accueil" },
    { id: "livres", label: "Mes livres" },
    { id: "emprunts", label: "Emprunts" },
    { id: "parametres", label: "Paramètres" },
];

function Tab() {
    const [activeId, setActiveId] = useState(TABS[0].id);
    const activeTab = TABS.find((tab) => tab.id === activeId) ?? TABS[0];

    return (
        <div className="layout">
            <aside className="sidebar">
                <div className="logo">
                    <img src={leafLogo} alt="" className="logo_img" />
                    <p className="logo_text">GreenLeaf Library</p>
                </div>

                <nav className="tabs">
                    {TABS.map((tab) => (
                        <button
                            key={tab.id}
                            type="button"
                            className={tab.id === activeId ? "tab tab--active" : "tab"}
                            aria-current={tab.id === activeId ? "page" : undefined}
                            onClick={() => setActiveId(tab.id)}
                        >
                            {tab.label}
                        </button>
                    ))}
                </nav>
            </aside>

            <main className="content">
                <h1>{activeTab.label}</h1>
                {/* Affichez ici le contenu selon activeId */}
            </main>
        </div>
    );
}

export default Tab;