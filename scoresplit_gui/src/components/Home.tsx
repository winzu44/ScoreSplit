// // @ts-nocheck

import { Button, HStack, Text, Input } from "@chakra-ui/react";
import { useEffect, useState } from "react";
import { Provider } from "./ui/provider";
import { Slider } from "@chakra-ui/react";
import { VStack } from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";
import { BrowserRouter as Router, Routes, Route, Link } from "react-router-dom";
import SplitDetector from "./SplitDetector";
import { useNavigate } from "react-router-dom";
import { Window } from "@tauri-apps/api/window";
import { Webview } from "@tauri-apps/api/webview";
import SplitViewer from "./SplitViewer";

const Home = () => {
  const navigate = useNavigate();
  const GoToCreate = () => {
    navigate("/SplitDetector");
  };
  const GoToDetect = () => {
    navigate("/VideoManager");
  };
  return (
    <Provider>
      <VStack>
        <text>Home page</text>
        <Button onClick={GoToCreate}>Create</Button>
        <Button onClick={GoToDetect}>Detect</Button>
      </VStack>
      <SplitViewer />

      {/* <Router> */}
      {/*   <nav> */}
      {/*     <Link to={"/SplitDetector"}>hoge</Link> */}
      {/*   </nav> */}
      {/*   <Routes> */}
      {/*     <Route path="/SplitDetector" element={<SplitDetector />} /> */}
      {/*   </Routes> */}
      {/* </Router> */}
    </Provider>
    // <Button colorPalette={"cyan"} >
    //   videomanager
    // </Button>
  );
};

export default Home;
