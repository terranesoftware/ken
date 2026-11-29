import "swiper/css";
import { Swiper, SwiperSlide } from "swiper/react";
import { Keyboard, Mousewheel } from "swiper/modules";
import "@fontsource/instrument-serif/400.css";
import "@fontsource/righteous/400.css";

import "./globals.css";
import Editor from "./components/Editor/Editor";
import Hero from "./components/Hero/Hero";

export default function App() {
  return (
    <Swiper
      direction="vertical"
      initialSlide={0}
      keyboard
      modules={[Keyboard, Mousewheel]}
      mousewheel
      slidesPerView={1}
      speed={500}
      style={{ height: "100dvh" }}
    >
      <SwiperSlide>
        <Hero />
      </SwiperSlide>
      <SwiperSlide>
        <Editor />
      </SwiperSlide>
    </Swiper>
  );
}
