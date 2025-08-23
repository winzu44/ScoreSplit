import { Button } from "@chakra-ui/react"
import { useEffect, useRef, useState } from "react";
import { Provider } from "./ui/provider";
import { Slider, useSlider } from "@chakra-ui/react";
import { VStack } from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";

const VideoManager = () => {
  const [image, setImage] = useState("")
  const [seekpos, setSeekpos] = useState([0.0])
  return (
    <Provider>
      <VStack>
        <img src={image} width={"320px"} />
        {seekpos}
        <Slider.Root
          width={"200px"}
          step={0.01}
          value={seekpos}
          onValueChange={(e) => setSeekpos(e.value)}
        >
          <Slider.Control>
            <Slider.Track>
              <Slider.Range />
            </Slider.Track>
            <Slider.Thumbs />
          </Slider.Control>
        </Slider.Root>
        <Button colorPalette={"cyan"} onClick={() => invoke('open_video')
          .then(() => console.log("ok"))
          .catch(() => console.log("err"))}>
          Open video
        </Button>
        <Button colorPalette={"cyan"} onClick={() => invoke('seek_video', { seekPos: seekpos[0] })
          .then(() => console.log("ok"))
          .catch(() => console.log("err"))}>
          Seek video
        </Button>
        <Button colorPalette={"cyan"} onClick={() => invoke('get_frame')
          .then((frame) => {
            const base64_str = "data:image/png;base64," + frame
            setImage(base64_str)
          })
          .catch(() => console.log("err"))}>
          Get frame
        </Button>
      </VStack>
    </Provider >
    // <Button colorPalette={"cyan"} >
    //   videomanager
    // </Button>
  )
}

export default VideoManager
