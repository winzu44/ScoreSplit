// // @ts-nocheck

import { Provider } from "./components/ui/provider";

import { Button, HStack, Stack } from "@chakra-ui/react";

import "react-image-crop/dist/ReactCrop.css";
import VideoManager from "./components/VideoManager";
import SplitDetector from "./components/SplitDetector";
import Home from "./components/Home";
import { BrowserRouter as Router, Routes, Route, Link } from "react-router-dom";

function App() {
    return (
        <main className="container">
            <Provider>
                <Provider>
                    {/* <text>hoge</text> */}
                    {/* <Button>Create</Button> */}
                    {/* <Button>Detect</Button> */}
                    <Router>
                        {/* <nav> */}
                        {/*   <Link to={"/"}>Home</Link> | */}
                        {/*   <Link to={"/SplitDetector"}>hoge</Link> */}
                        {/* </nav> */}
                        <Routes>
                            <Route path="/" element={<Home />} />
                            <Route path="/SplitDetector" element={<SplitDetector />} />
                            <Route path="/VideoManager" element={<VideoManager />} />
                        </Routes>
                    </Router>
                </Provider>
            </Provider>
        </main>
    );
}

export default App;
