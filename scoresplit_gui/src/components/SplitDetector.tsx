// // @ts-nocheck

import { Button, HStack, Text, Input } from "@chakra-ui/react";
import { useEffect, useState } from "react";
import { Provider } from "./ui/provider";
import { Slider } from "@chakra-ui/react";
import { VStack } from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";

import { useNavigate } from "react-router-dom";

const SplitDetector = () => {
  const navigate = useNavigate();
  const GoToHome = () => {
    navigate("/");
  };
  return (
    <Provider>
      <text>hoge</text>
      <Button
        onClick={() => {
          invoke("video_test");
        }}
      >
        test
      </Button>
      <Button onClick={GoToHome}>Back to Home</Button>
    </Provider>
    // <Button colorPalette={"cyan"} >
    //   videomanager
    // </Button>
  );
};

export default SplitDetector;
