import { Children, isValidElement, useState, type ReactNode } from "react";
import leafLogo from "./assets/logo.svg";
import "./Tab.css";

type PanelProps = { id: string; className?: string; children?: ReactNode };

function Tabs({ children }: { children: ReactNode }) {
    const panels = Children.toArray(children).filter(
        (child) => isValidElement<PanelProps>(child) && Boolean(child.props.id)
    ) as React.ReactElement<PanelProps>[];

    const [activeId, setActiveId] = useState(panels[0]?.props.id);
    const activePanel = panels.find((p) => p.props.id === activeId) ?? panels[0];

    return (
        <div className="layout">
            <aside className="sidebar">
                <div className="logo">
                    <img src={leafLogo} alt="" className="logo_img" />
                    <p className="logo_text">GreenLeaf Library</p>
                </div>

                <nav className="tabs">
                    {panels.map(({ props }) => (
                        <button
                            key={props.id}
                            type="button"
                            className={props.id === activePanel?.props.id ? "tab tab--active" : "tab"}
                            aria-current={props.id === activePanel?.props.id ? "page" : undefined}
                            onClick={() => setActiveId(props.id)}
                        >
                            {props.id}
                        </button>
                    ))}
                </nav>
            </aside>

            <main className="content">{activePanel}</main>
        </div>
    );
}

export default Tabs;