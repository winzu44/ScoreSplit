import { Button, HStack } from "@chakra-ui/react";
import { useEffect, useState } from "react";
import { Provider } from "./ui/provider";
import { Slider } from "@chakra-ui/react";
import { VStack } from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";

import { ReactCrop, type Crop } from "react-image-crop";
import "react-image-crop/dist/ReactCrop.css";

const IMAGE_WIDTH = 1280;
const IMAGE_HEIGHT = 720;

const VideoManager = () => {
  const [crop, setCrop] = useState<Crop>({
    unit: "%",
    x: 25,
    y: 25,
    width: 50,
    height: 50,
  });
  const [image, setImage] = useState("");
  const [seekpos, setSeekpos] = useState([0.0]);

  useEffect(() => {
    console.log(crop);
  }, [crop]);

  useEffect(() => {
    console.log(seekpos);

    // invoke("seek_video", { seekPos: seekpos[0] })
    //   .then(() => console.log("ok"))
    //   .catch(() => console.log("err"));
    // invoke("get_frame")
    //   .then((frame) => {
    //     const base64_str = "data:image/png;base64," + frame;
    //     setImage(base64_str);
    //   })
    //   .catch(() => console.log("err"));
  }, [seekpos]);

  /// function for mouse wheel call back (for seek video)
  const wheelCallback = (e: React.WheelEvent<HTMLDivElement>) => {
    console.log(e.deltaY);
    // when wheel down
    let change_value = 0.0;
    if (e.deltaY > 0) {
      change_value = -0.1;
    } else {
      change_value = 0.1;
    }
    setSeekpos((prev) => {
      const val = [...prev];
      val[0] += change_value;
      return val;
    });
  };
  return (
    <Provider>
      <HStack>
        <VStack>
          <ReactCrop crop={crop} onChange={(c) => setCrop(c)}>
            <img src={image} width={IMAGE_WIDTH} height={IMAGE_HEIGHT} />
          </ReactCrop>
          {seekpos}
          <Slider.Root
            width={IMAGE_WIDTH}
            step={0.01}
            value={seekpos}
            onWheel={wheelCallback}
            onValueChange={(e) => {
              setSeekpos(e.value);
            }}
            onValueChangeEnd={() => {
              invoke("seek_video", { seekPos: seekpos[0] })
                .then(() => console.log("ok"))
                .catch(() => console.log("err"));
              invoke("get_frame")
                .then((frame) => {
                  const base64_str = "data:image/png;base64," + frame;
                  setImage(base64_str);
                })
                .catch(() => console.log("err"));
            }}
          >
            <Slider.Control>
              <Slider.Track>
                <Slider.Range />
              </Slider.Track>
              <Slider.Thumbs />
            </Slider.Control>
          </Slider.Root>
          <Button
            colorPalette={"cyan"}
            onClick={() =>
              invoke("open_video")
                .then(() => console.log("ok"))
                .catch(() => console.log("err"))
            }
          >
            Open video
          </Button>
        </VStack>

        <VStack>
          <Button
            colorPalette={"cyan"}
            onClick={() =>
              invoke("seek_video", { seekPos: seekpos[0] })
                .then(() => console.log("ok"))
                .catch(() => console.log("err"))
            }
          >
            Seek video
          </Button>
          <Button
            colorPalette={"cyan"}
            onClick={() =>
              invoke("get_frame")
                .then((frame) => {
                  const base64_str = "data:image/png;base64," + frame;
                  setImage(base64_str);
                })
                .catch(() => console.log("err"))
            }
          >
            Get frame
          </Button>
          <Button
            colorPalette={"cyan"}
            onClick={() =>
              invoke("crop_frame", {
                x: crop.x / (IMAGE_WIDTH / 100.0),
                y: crop.y / (IMAGE_HEIGHT / 100.0),
                width: crop.width / (IMAGE_WIDTH / 100.0),
                height: crop.height / (IMAGE_HEIGHT / 100.0),
              })
                .then((frame) => {
                  console.log(frame);
                })
                .catch(() => console.log("err"))
            }
          >
            Crop frame
          </Button>
          <Button
            colorPalette={"cyan"}
            onClick={() =>
              invoke("detect_score")
                .then((score) => {
                  console.log(score);
                })
                .catch(() => console.log("err on detecting score"))
            }
          >
            Detect
          </Button>
        </VStack>
      </HStack>
    </Provider>
    // <Button colorPalette={"cyan"} >
    //   videomanager
    // </Button>
  );
};

export default VideoManager;
