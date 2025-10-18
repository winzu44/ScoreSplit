// // @ts-nocheck

import { Button, HStack, Text, Input } from "@chakra-ui/react";
import { useEffect, useState } from "react";
import { Provider } from "./ui/provider";
import { Slider } from "@chakra-ui/react";
import { VStack } from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";

import { ReactCrop, type Crop } from "react-image-crop";
import "react-image-crop/dist/ReactCrop.css";

import { useNavigate } from "react-router-dom";
const IMAGE_WIDTH = 1280;
const IMAGE_HEIGHT = 720;

// type for create Splits
type Split = {
    image: string;
    x: number;
    y: number;
    width: number;
    height: number;
};

const VideoManager = () => {
    const [crop, setCrop] = useState<Crop>({
        unit: "%",
        x: 0,
        y: 0,
        width: 0,
        height: 0,
    });
    const [image, setImage] = useState("");
    const [score, setScore] = useState<Split>({
        image: "",
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    });
    const [trigger, setTrigger] = useState<Split>({
        image: "",
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    });

    const [detectedscore, setDetectedscore] = useState(0);
    const [seekpos, setSeekpos] = useState([0.0]);
    const [splitname, setSplitname] = useState("");
    const header = "data:image/png;base64,";

    useEffect(() => { }, [crop]);

    useEffect(() => {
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
    const navigate = useNavigate();
    const GoToHome = () => {
        navigate("/");
    };
    return (
        <Provider>
            <HStack>
                <VStack>
                    <ReactCrop crop={crop} onChange={(c) => setCrop(c)}>
                        <img
                            src={header + image}
                            width={IMAGE_WIDTH}
                            height={IMAGE_HEIGHT}
                        />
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
                                    const base64_str: any = frame;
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
                    <Button onClick={GoToHome}>Back to Home</Button>
                </VStack>

                <VStack>
                    <HStack>
                        <Button
                            colorPalette={"cyan"}
                            onClick={() => {
                                const x = crop.x / (IMAGE_WIDTH / 100.0);
                                const y = crop.y / (IMAGE_HEIGHT / 100.0);
                                const width = crop.width / (IMAGE_WIDTH / 100.0);
                                const height = crop.height / (IMAGE_HEIGHT / 100.0);
                                // call crop_frame
                                invoke("crop_frame", { x, y, width, height })
                                    .then((frame) => {
                                        // crop location of score, then set the image
                                        const base64_str: any = frame;
                                        const score: Split = {
                                            image: base64_str,
                                            x,
                                            y,
                                            width,
                                            height,
                                        };
                                        setScore(score);
                                    })
                                    .catch(() => console.log("err"));
                            }}
                        >
                            Add Score Image
                        </Button>
                        <img src={header + score.image} width={200} height={200} />
                    </HStack>
                    <HStack>
                        <Button
                            colorPalette={"cyan"}
                            onClick={() =>
                                invoke("detect_score")
                                    .then((score: any) => {
                                        setDetectedscore(score);
                                    })
                                    .catch(() => console.log("err on detecting score"))
                            }
                        >
                            Test Detect
                        </Button>
                        <Text>{detectedscore}</Text>
                    </HStack>
                    <HStack>
                        <Button
                            colorPalette={"cyan"}
                            onClick={() => {
                                const x = crop.x / (IMAGE_WIDTH / 100.0);
                                const y = crop.y / (IMAGE_HEIGHT / 100.0);
                                const width = crop.width / (IMAGE_WIDTH / 100.0);
                                const height = crop.height / (IMAGE_HEIGHT / 100.0);
                                // call crop_frame
                                invoke("crop_frame", { x, y, width, height })
                                    .then((frame) => {
                                        // crop location of score, then set the image
                                        const base64_str: any = frame;
                                        const trigger: Split = {
                                            image: base64_str,
                                            x,
                                            y,
                                            width,
                                            height,
                                        };
                                        setTrigger(trigger);
                                    })
                                    .catch(() => console.log("err"));
                            }}
                        >
                            Add Trigger Image
                        </Button>
                        <img src={header + trigger.image} width={200} height={200} />
                    </HStack>
                    <HStack>
                        <Button
                            colorPalette={"cyan"}
                            onClick={() =>
                                invoke("add_split", {
                                    splitScore: score,
                                    splitTrigger: trigger,
                                    name: splitname,
                                })
                                    .then((score: any) => { })
                                    .catch((val) => console.log(val))
                            }
                        >
                            Add split
                        </Button>
                        <Input
                            value={splitname}
                            onChange={(e) => {
                                setSplitname(e.target.value);
                            }}
                        ></Input>
                        <Button
                            colorPalette={"cyan"}
                            onClick={() => {
                                invoke("get_properties")
                                    .then((props: any) => { console.log(props) })
                                    .catch((val) => console.log(val))

                                invoke("save_splits")
                                    .then((score: any) => { })
                                    .catch((val) => console.log(val))
                            }
                            }
                        >
                            Save splits
                        </Button>
                    </HStack>
                </VStack>
            </HStack >
        </Provider >
        // <Button colorPalette={"cyan"} >
        //   videomanager
        // </Button>
    );
};

export default VideoManager;
