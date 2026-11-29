import { useRef, useState } from "react";

import Heading from "./components/Heading/Heading";
import styles from "./Editor.module.css";

const { body, divider, editor, file, filesystem, pane } = styles;

export default function Editor() {
  const editorRef = useRef<HTMLDivElement>(null);
  
  const [width, setWidth] = useState(308);
  
  return (
    <div
      className={editor}
      data-width={width}
      ref={editorRef}
    >
      <section className={`${filesystem} ${pane}`}>
        {/* Placeholder */}
        <Heading
          nameString="ken/"
          pathString="~\Desktop"
        />
        <div className={body} />
      </section>
      <div
        className={divider}
        onPointerDown={pe => pe.currentTarget.setPointerCapture(pe.pointerId)}
        onPointerMove={pe => {
          if (pe.currentTarget.hasPointerCapture(pe.pointerId)) {
            const cw = editorRef.current!.clientWidth;
            
            setWidth(width => Math.min(cw - 10, Math.max(10, width + pe.movementX)))
          }
        }}
      />
      <section className={`${file} ${pane}`}>
        {/* Placeholder */}
        <Heading
          nameString="untitled"
          pathString=""
        />
        <div className={body} />
      </section>
    </div>
  );
}
