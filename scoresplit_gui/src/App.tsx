import { useState } from "react";
import reactLogo from "./assets/react.svg";
import { invoke } from "@tauri-apps/api/core";

import { Provider } from "./components/ui/provider"
import { Button, HStack } from "@chakra-ui/react"

function App() {

  return (
    <main className="container">
      <Provider>
        <Button colorPalette={"cyan"} onClick={() => invoke('test_command')}>
          call rust
        </Button>
      </Provider>
    </main >
  );
}

export default App;
