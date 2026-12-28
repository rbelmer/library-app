import Tabs from "./Tab";
import Members from "./windows/Members"
 
function App() {
    return (
        <Tabs>
            <div id="Members" className="tab_content">
              <Members/>
            </div>
            <div id="Books" className="tab_content">lorem ipsum</div>
            <div id="Authors" className="tab_content">lorem ipsum</div>
        </Tabs>
    );
}
 
export default App;
