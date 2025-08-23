import { useEffect, useRef, useState } from "react";
import reactLogo from "./assets/react.svg";
import { invoke } from "@tauri-apps/api/core";

import { Provider } from "./components/ui/provider"
import { Button, HStack } from "@chakra-ui/react"
import { Image } from "@chakra-ui/react"
import { Stack } from "@chakra-ui/react";

import 'react-image-crop/dist/ReactCrop.css'
import ReactCrop, { type Crop } from 'react-image-crop'
import VideoManager from "./components/VideoManager";
function CropImage() {
}

function App() {
  const [crop, setCrop] = useState<Crop>()



  useEffect(() => {
    console.log(crop)
  })

  return (
    <main className="container">
      <Provider>
        <Stack>

          <Button colorPalette={"cyan"} onClick={() => invoke('test_command')}>
            call rust
          </Button>
          <VideoManager />
        </Stack>


      </Provider>
    </main >
  );
}

export default App;
