import { FilePlus, FolderOpen } from "lucide-react";

import styles from "./Start.module.css";

const { action, actions, at, button, container, heading, separator } = styles;

export default function Start() {
  return (
    <div className={container}>
      <section className={actions}>
        <h2 className={heading}>
          START
        </h2>
        <button className={button}>
          <span className={action}>
            <FilePlus />
            <span className={at}>
              New
            </span>
          </span>
          <span>
            Ctrl+N
          </span>
        </button>
        <button className={button}>
          <span className={action}>
            <FolderOpen />
            <span className={at}>
              Open
            </span>
          </span>
          <span>
            Ctrl+O
          </span>
        </button>
      </section>
      <hr className={separator} />
      <section>
        <h2 className={heading}>
          RECENT
        </h2>
        <p>Nothing here yet.</p>
      </section>
    </div>
  );
}