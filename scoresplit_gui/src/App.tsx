import { Provider } from "./components/ui/provider";

import { Stack } from "@chakra-ui/react";

import "react-image-crop/dist/ReactCrop.css";
import VideoManager from "./components/VideoManager";

function App() {
  return (
    <main className="container">
      <Provider>
        <Stack>
          <VideoManager />
        </Stack>
      </Provider>
    </main>
  );
}

export default App;
